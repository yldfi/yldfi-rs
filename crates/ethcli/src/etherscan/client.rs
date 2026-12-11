//! Extended Etherscan client
//!
//! Wraps `foundry-block-explorers::Client` with additional functionality:
//! - Signature cache for function/event lookups
//! - 4byte.directory integration
//! - Token metadata via eth_call proxy
//! - Cached ABI fetches and `AbiError` mapping for the contract endpoints

use crate::config::Chain;
use std::collections::HashMap;
use std::sync::LazyLock;

/// Well-known function signatures that should be prioritized over hash collisions
/// Format: selector -> canonical signature
static KNOWN_FUNCTION_SIGNATURES: LazyLock<HashMap<&'static str, &'static str>> =
    LazyLock::new(|| {
        HashMap::from([
            // ERC20
            ("0xa9059cbb", "transfer(address,uint256)"),
            ("0x23b872dd", "transferFrom(address,address,uint256)"),
            ("0x095ea7b3", "approve(address,uint256)"),
            ("0x70a08231", "balanceOf(address)"),
            ("0xdd62ed3e", "allowance(address,address)"),
            ("0x18160ddd", "totalSupply()"),
            ("0x06fdde03", "name()"),
            ("0x95d89b41", "symbol()"),
            ("0x313ce567", "decimals()"),
            // ERC721
            ("0x6352211e", "ownerOf(uint256)"),
            ("0x42842e0e", "safeTransferFrom(address,address,uint256)"),
            (
                "0xb88d4fde",
                "safeTransferFrom(address,address,uint256,bytes)",
            ),
            ("0xe985e9c5", "isApprovedForAll(address,address)"),
            ("0xa22cb465", "setApprovalForAll(address,bool)"),
            ("0x081812fc", "getApproved(uint256)"),
            // Common
            ("0x8da5cb5b", "owner()"),
            ("0x715018a6", "renounceOwnership()"),
            ("0xf2fde38b", "transferOwnership(address)"),
            ("0x5c975abb", "paused()"),
            ("0x8456cb59", "pause()"),
            ("0x3f4ba83a", "unpause()"),
            // Uniswap/DEX
            (
                "0x38ed1739",
                "swapExactTokensForTokens(uint256,uint256,address[],address,uint256)",
            ),
            (
                "0x7ff36ab5",
                "swapExactETHForTokens(uint256,address[],address,uint256)",
            ),
            (
                "0x18cbafe5",
                "swapExactTokensForETH(uint256,uint256,address[],address,uint256)",
            ),
            ("0x022c0d9f", "swap(uint256,uint256,address,bytes)"),
            // Proxy patterns
            ("0x3659cfe6", "upgradeTo(address)"),
            ("0x4f1ef286", "upgradeToAndCall(address,bytes)"),
            ("0x5c60da1b", "implementation()"),
            // Multicall
            ("0xac9650d8", "multicall(bytes[])"),
            ("0x5ae401dc", "multicall(uint256,bytes[])"),
        ])
    });

/// Well-known event signatures that should be prioritized over hash collisions
/// Format: topic0 -> canonical signature
static KNOWN_EVENT_SIGNATURES: LazyLock<HashMap<&'static str, &'static str>> =
    LazyLock::new(|| {
        HashMap::from([
            // ERC20
            (
                "0xddf252ad1be2c89b69c2b068fc378daa952ba7f163c4a11628f55a4df523b3ef",
                "Transfer(address,address,uint256)",
            ),
            (
                "0x8c5be1e5ebec7d5bd14f71427d1e84f3dd0314c0f7b2291e5b200ac8c7c3b925",
                "Approval(address,address,uint256)",
            ),
            // Common
            (
                "0x8be0079c531659141344cd1fd0a4f28419497f9722a3daafe3b4186f6b6457e0",
                "OwnershipTransferred(address,address)",
            ),
            (
                "0x62e78cea01bee320cd4e420270b5ea74000d11b0c9f74754ebdbfc544b05a258",
                "Paused(address)",
            ),
            (
                "0x5db9ee0a495bf2e6ff9c91a7834c1ba4fdd244a5e8aa4e537bd38aeae4b073aa",
                "Unpaused(address)",
            ),
            // Uniswap
            (
                "0xd78ad95fa46c994b6551d0da85fc275fe613ce37657fb8d5e3d130840159d822",
                "Swap(address,uint256,uint256,uint256,uint256,address)",
            ),
            (
                "0x1c411e9a96e071241c2f21f7726b17ae89e3cab4c78be50e062b03a9fffbbad1",
                "Sync(uint112,uint112)",
            ),
            (
                "0x4c209b5fc8ad50758f13e2e1088ba56a560dff690a1c6fef26394f4c03821c4f",
                "Mint(address,uint256,uint256)",
            ),
            (
                "0xdccd412f0b1252819cb1fd330b93224ca42612892bb3f4f789976e6d81936496",
                "Burn(address,uint256,uint256,address)",
            ),
        ])
    });

/// Reorder signatures to prioritize known canonical signatures
fn prioritize_known_signatures(
    selector: &str,
    mut signatures: Vec<String>,
    known: &HashMap<&'static str, &'static str>,
) -> Vec<String> {
    if let Some(&canonical) = known.get(selector) {
        // Find and move the canonical signature to the front
        if let Some(pos) = signatures.iter().position(|s| s == canonical) {
            let sig = signatures.remove(pos);
            signatures.insert(0, sig);
        } else {
            // Canonical signature not in results, add it at the front
            signatures.insert(0, canonical.to_string());
        }
    }
    signatures
}

/// Normalize a hex selector to lowercase with 0x prefix
/// Uses Cow to avoid allocation when selector is already normalized
fn normalize_hex_selector(selector: &str) -> Cow<'_, str> {
    let without_prefix = selector.strip_prefix("0x").unwrap_or(selector);

    // Check if already lowercase
    let is_lowercase = without_prefix.bytes().all(|b| !b.is_ascii_uppercase());

    if selector.starts_with("0x") && is_lowercase {
        // Already normalized, return borrowed
        Cow::Borrowed(selector)
    } else {
        // Need to normalize
        Cow::Owned(format!("0x{}", without_prefix.to_lowercase()))
    }
}

use crate::error::{sanitize_error_message, AbiError, Result};
use crate::etherscan::fallback::{self, Origin};
use crate::etherscan::limiter;
use crate::etherscan::support::describe_etherscan_error;
use crate::etherscan::SignatureCache;
use crate::utils::{
    decode_string_from_hex, decode_uint8_from_hex, get_shared_http_client,
    should_disable_proxy_detection, urlencoding_encode, TokenMetadata,
};
use alloy::json_abi::JsonAbi;
use alloy::primitives::Address;
use alloy_chains::Chain as AlloyChain;
use foundry_block_explorers::contract::{ContractCreationData, ContractMetadata};
use foundry_block_explorers::errors::EtherscanError;
use foundry_block_explorers::Client as EtherscanClient;
use std::borrow::Cow;
use std::str::FromStr;
use std::sync::{Arc, OnceLock};
use std::time::Duration;

/// Etherscan's multichain (V2) API endpoint
const ETHERSCAN_V2_API_URL: &str = "https://api.etherscan.io/v2/api";

/// Longest Etherscan response text quoted in an error message
const MAX_ERROR_CONTENT: usize = 300;

/// HTTP client for foundry-block-explorers, shared so that building a [`Client`]
/// per request does not open a new connection pool. Same timeout and proxy
/// setting as [`get_shared_http_client`], on the reqwest major the library uses.
fn explorer_http_client() -> Result<reqwest_explorers::Client> {
    static CLIENT: OnceLock<std::result::Result<reqwest_explorers::Client, String>> =
        OnceLock::new();
    CLIENT
        .get_or_init(|| {
            let mut builder = reqwest_explorers::Client::builder()
                .timeout(Duration::from_secs(30))
                .pool_max_idle_per_host(10)
                .pool_idle_timeout(Duration::from_secs(90));
            if should_disable_proxy_detection() {
                builder = builder.no_proxy();
            }
            builder
                .build()
                .map_err(|e| format!("Failed to initialize HTTP client: {}", e))
        })
        .clone()
        .map_err(|e| AbiError::HttpClientInit(e).into())
}

/// Extended Etherscan client with signature caching and 4byte lookups
pub struct Client {
    /// Inner foundry-block-explorers client
    inner: EtherscanClient,
    /// HTTP client for 4byte.directory and eth_call
    http: reqwest::Client,
    /// Signature cache
    cache: Arc<SignatureCache>,
    /// Chain
    chain: Chain,
    /// API key (if any)
    api_key: Option<String>,
}

impl Client {
    /// Create a new client for the given chain
    ///
    /// Uses a shared HTTP client (PERF-003 fix) to avoid duplicate connection pools.
    pub fn new(chain: Chain, api_key: Option<String>) -> Result<Self> {
        Self::with_cache(chain, api_key, SignatureCache::shared())
    }

    /// Create a new client with a shared cache
    ///
    /// Chains that alloy-chains knows use its explorer API URL. Other chain IDs
    /// fall back to Etherscan's multichain endpoint (`?chainid=<id>`).
    pub fn with_cache(
        chain: Chain,
        api_key: Option<String>,
        cache: Arc<SignatureCache>,
    ) -> Result<Self> {
        // Use shared HTTP clients to avoid duplicate connection pools
        let http = get_shared_http_client()
            .map_err(AbiError::HttpClientInit)?
            .clone();

        let chain_id = chain.chain_id();
        let alloy_chain = AlloyChain::from_id(chain_id);
        let builder = EtherscanClient::builder().with_client(explorer_http_client()?);

        let (builder, is_etherscan) = match builder.clone().chain(alloy_chain) {
            Ok(builder) => (builder, alloy_api_is_etherscan(alloy_chain)),
            Err(EtherscanError::ChainNotSupported(_)) => (
                builder
                    .with_api_url(format!("{ETHERSCAN_V2_API_URL}?chainid={chain_id}"))
                    .and_then(|b| {
                        b.with_url(chain.explorer_url().unwrap_or("https://etherscan.io"))
                    })
                    .map_err(|e| AbiError::EtherscanFetch(format!("Unsupported chain: {}", e)))?,
                true,
            ),
            Err(e) => {
                return Err(AbiError::EtherscanFetch(format!("Unsupported chain: {}", e)).into())
            }
        };

        // The key is an Etherscan key: never send it to the third-party
        // explorers alloy-chains lists for some chains (Blockscout, Routescan, ...).
        // Where that explorer is hosted by Blockscout and the user has a
        // Blockscout key, use Blockscout's multichain API with that key instead
        // of the deprecated keyless per-chain API. Self-hosted Blockscout
        // instances (on the chain's own domain) are left as they are.
        let builder = if is_etherscan {
            builder.with_api_key(api_key.as_deref().unwrap_or_default())
        } else if let (Some(key), true) = (
            fallback::blockscout_api_key(),
            alloy_api_is_hosted_blockscout(alloy_chain),
        ) {
            builder
                .with_api_url(format!(
                    "{}/v2/api?chain_id={chain_id}",
                    fallback::BLOCKSCOUT_PRO_API
                ))
                .map_err(|e| AbiError::EtherscanFetch(format!("Unsupported chain: {}", e)))?
                .with_api_key(key)
        } else {
            builder
        };

        let inner = builder
            .build()
            .map_err(|e| AbiError::EtherscanFetch(format!("Failed to build client: {}", e)))?;

        Ok(Self {
            inner,
            http,
            cache,
            chain,
            api_key,
        })
    }

    /// Get the inner foundry-block-explorers client
    pub fn inner(&self) -> &EtherscanClient {
        &self.inner
    }

    /// Get the chain
    pub fn chain(&self) -> Chain {
        self.chain
    }

    /// Fail fast if Etherscan no longer serves this client's chain.
    ///
    /// Call before using Etherscan API methods (via `Deref` to the inner
    /// client). Signature lookups (4byte/cache) do not need this.
    pub fn ensure_api_supported(&self) -> Result<()> {
        super::support::ensure_etherscan_supported(self.chain.chain_id())?;
        Ok(())
    }

    /// Get cache statistics
    pub fn cache_stats(&self) -> crate::etherscan::CacheStats {
        self.cache.stats()
    }

    /// Get the signature cache
    pub fn cache(&self) -> &SignatureCache {
        &self.cache
    }

    // ========================================================================
    // Contract endpoints with ethcli error mapping
    // ========================================================================

    /// Return the ABI for `address` from the local ABI cache, if present.
    pub fn cached_abi(&self, address: &str) -> Option<JsonAbi> {
        let (json, _) = self.cache.get_abi(self.chain.chain_id(), address)?;
        serde_json::from_str(&json).ok()
    }

    /// Fetch a verified contract's ABI and store it in the local ABI cache.
    /// Does not read the cache; see [`Self::cached_abi`]. See
    /// [`Self::fetch_abi_with_origin`] for where it comes from.
    pub async fn fetch_abi(&self, address: &str) -> Result<JsonAbi> {
        Ok(self.fetch_abi_with_origin(address).await?.0)
    }

    /// Fetch a verified contract's ABI from Etherscan (`contract/getabi`,
    /// retried on rate limits). When Etherscan does not have it or cannot be
    /// used, try Sourcify, then Blockscout. Returns where it came from.
    pub async fn fetch_abi_with_origin(&self, address: &str) -> Result<(JsonAbi, Origin)> {
        let addr = parse_address(address)?;
        let primary: Result<JsonAbi> = async {
            self.ensure_api_supported()?;
            Ok(with_rate_limit_retry(|| self.inner.contract_abi(addr))
                .await
                .map_err(|e| map_etherscan_error(e, address))?)
        }
        .await;

        let (abi, origin) = match primary {
            Ok(abi) => (abi, Origin::Etherscan),
            Err(err) => match fallback::find_verified(
                &self.http,
                self.chain.chain_id(),
                &addr.to_checksum(None),
            )
            .await
            {
                fallback::Fallback::Found(found) => (found.abi, found.origin),
                other => return Err(fallback_error(err, other)),
            },
        };

        let json = serde_json::to_string(&abi)
            .map_err(|e| AbiError::ParseError(format!("Failed to serialize ABI: {}", e)))?;
        self.cache
            .set_abi(self.chain.chain_id(), address, &json, None);
        Ok((abi, origin))
    }

    /// Fetch verified source code and metadata. See
    /// [`Self::source_code_with_origin`].
    pub async fn source_code(&self, address: &str) -> Result<ContractMetadata> {
        Ok(self.source_code_with_origin(address).await?.0)
    }

    /// Fetch verified source code and metadata from Etherscan
    /// (`contract/getsourcecode`, retried on rate limits). When Etherscan does
    /// not have it or cannot be used, try Sourcify, then Blockscout.
    pub async fn source_code_with_origin(
        &self,
        address: &str,
    ) -> Result<(ContractMetadata, Origin)> {
        let addr = parse_address(address)?;
        let primary: Result<ContractMetadata> = async {
            self.ensure_api_supported()?;
            let metadata = with_rate_limit_retry(|| self.inner.contract_source_code(addr))
                .await
                .map_err(|e| map_etherscan_error(e, address))?;
            let has_source = metadata
                .items
                .iter()
                .any(|item| !item.source_code.source_code().trim().is_empty());
            if !has_source {
                return Err(AbiError::ContractNotVerified(address.to_string()).into());
            }
            Ok(metadata)
        }
        .await;

        match primary {
            Ok(metadata) => Ok((metadata, Origin::Etherscan)),
            Err(err) => match fallback::find_verified(
                &self.http,
                self.chain.chain_id(),
                &addr.to_checksum(None),
            )
            .await
            {
                fallback::Fallback::Found(found) => Ok((
                    ContractMetadata {
                        items: vec![found.to_metadata()],
                    },
                    found.origin,
                )),
                other => Err(fallback_error(err, other)),
            },
        }
    }

    /// Fetch the creation tx and deployer (`contract/getcontractcreation`).
    pub async fn creation_data(&self, address: &str) -> Result<ContractCreationData> {
        self.ensure_api_supported()?;
        let addr = parse_address(address)?;
        Ok(
            with_rate_limit_retry(|| self.inner.contract_creation_data(addr))
                .await
                .map_err(|e| map_etherscan_error(e, address))?,
        )
    }

    /// Gas oracle (`gastracker/gasoracle`), paced and retried on rate limits
    pub async fn gas_oracle(
        &self,
    ) -> std::result::Result<foundry_block_explorers::gas::GasOracle, EtherscanError> {
        with_rate_limit_retry(|| self.inner.gas_oracle()).await
    }

    /// Confirmation time estimate (`gastracker/gasestimate`), paced and
    /// retried on rate limits
    pub async fn gas_estimate(
        &self,
        gas_price: alloy::primitives::U256,
    ) -> std::result::Result<u32, EtherscanError> {
        with_rate_limit_retry(|| self.inner.gas_estimate(gas_price)).await
    }

    // ========================================================================
    // Signature lookups (our unique value-add)
    // ========================================================================

    /// Lookup function signature by 4-byte selector
    ///
    /// Checks cache first, then queries 4byte.directory.
    /// Returns the first (most popular) result.
    pub async fn lookup_selector(&self, selector: &str) -> Option<String> {
        if let Some(sig) = self.cache.get_function(&normalize_hex_selector(selector)) {
            return Some(sig);
        }
        self.lookup_selector_all(selector)
            .await
            .and_then(|v| v.into_iter().next())
    }

    /// Lookup all function signatures by 4-byte selector
    ///
    /// Returns all matching signatures from 4byte.directory, sorted by popularity.
    /// The first result is typically the most common/correct one.
    /// If 4byte.directory has no results, falls back to searching cached ABIs.
    pub async fn lookup_selector_all(&self, selector: &str) -> Option<Vec<String>> {
        // PERF-009 fix: avoid allocation if already normalized
        let normalized = normalize_hex_selector(selector);

        // Check negative cache first - skip lookup if we recently found nothing
        if self.cache.is_not_found(&normalized) {
            tracing::debug!("Selector {} in negative cache, skipping lookup", normalized);
            return None;
        }
        let cached = self.cache.get_function(&normalized);

        // Try 4byte.directory first
        let url = format!(
            "https://www.4byte.directory/api/v1/signatures/?hex_signature={}",
            normalized
        );

        // Only a successful, parseable, empty answer is "not found"; a 429,
        // a 5xx or a broken body says nothing and must not be cached as such
        let mut answered_empty = false;
        let response = self
            .http
            .get(&url)
            .send()
            .await
            .ok()
            .filter(|r| r.status().is_success());
        if let Some(response) = response {
            if let Ok(json) = response.json::<serde_json::Value>().await {
                answered_empty = json["results"].as_array().is_some_and(|a| a.is_empty());
                // Get all results
                let results: Vec<String> = json["results"]
                    .as_array()
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|r| r.get("text_signature")?.as_str().map(String::from))
                            .collect()
                    })
                    .unwrap_or_default();

                if !results.is_empty() {
                    // Prioritize known signatures over hash collisions
                    let results = prioritize_known_signatures(
                        &normalized,
                        results,
                        &KNOWN_FUNCTION_SIGNATURES,
                    );
                    // Cache the first (now prioritized) result for future single lookups
                    self.cache.set_function(&normalized, &results[0]);
                    tracing::debug!("Cached selector {} -> {}", normalized, results[0]);
                    return Some(results);
                }
            }
        }

        // Fallback: search cached ABIs for matching function
        let selector_bytes: [u8; 4] =
            hex::decode(normalized.strip_prefix("0x").unwrap_or(&normalized))
                .ok()?
                .try_into()
                .ok()?;

        if let Some(sig) = self.cache.find_function_in_abis(&selector_bytes) {
            self.cache.set_function(&normalized, &sig);
            tracing::debug!("Found selector {} in cached ABI -> {}", normalized, sig);
            return Some(vec![sig]);
        }

        // 4byte unreachable: an earlier answer is better than nothing
        if let Some(sig) = cached {
            return Some(vec![sig]);
        }
        if !answered_empty {
            return None;
        }

        // Nothing found anywhere - add to negative cache to avoid repeated lookups
        self.cache.set_not_found(&normalized);
        tracing::debug!("Selector {} not found, added to negative cache", normalized);
        None
    }

    /// Lookup event signature by topic0 hash
    ///
    /// Checks cache first, then queries 4byte.directory.
    /// Returns the first (most popular) result.
    pub async fn lookup_event(&self, topic0: &str) -> Option<String> {
        if let Some(sig) = self.cache.get_event(&normalize_hex_selector(topic0)) {
            return Some(sig);
        }
        self.lookup_event_all(topic0)
            .await
            .and_then(|v| v.into_iter().next())
    }

    /// Lookup all event signatures by topic0 hash
    ///
    /// Returns all matching signatures from 4byte.directory, sorted by popularity.
    /// If 4byte.directory has no results, falls back to searching cached ABIs.
    pub async fn lookup_event_all(&self, topic0: &str) -> Option<Vec<String>> {
        // PERF-009 fix: avoid allocation if already normalized
        let normalized = normalize_hex_selector(topic0);

        // Check negative cache first - skip lookup if we recently found nothing
        if self.cache.is_not_found(&normalized) {
            tracing::debug!("Event {} in negative cache, skipping lookup", normalized);
            return None;
        }
        let cached = self.cache.get_event(&normalized);

        // Try 4byte.directory first
        let url = format!(
            "https://www.4byte.directory/api/v1/event-signatures/?hex_signature={}",
            normalized
        );

        // Only a successful, parseable, empty answer is "not found"; a 429,
        // a 5xx or a broken body says nothing and must not be cached as such
        let mut answered_empty = false;
        let response = self
            .http
            .get(&url)
            .send()
            .await
            .ok()
            .filter(|r| r.status().is_success());
        if let Some(response) = response {
            if let Ok(json) = response.json::<serde_json::Value>().await {
                answered_empty = json["results"].as_array().is_some_and(|a| a.is_empty());
                // Get all results
                let results: Vec<String> = json["results"]
                    .as_array()
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|r| r.get("text_signature")?.as_str().map(String::from))
                            .collect()
                    })
                    .unwrap_or_default();

                if !results.is_empty() {
                    // Prioritize known signatures over hash collisions
                    let results =
                        prioritize_known_signatures(&normalized, results, &KNOWN_EVENT_SIGNATURES);
                    // Cache the first (now prioritized) result for future single lookups
                    self.cache.set_event(&normalized, &results[0]);
                    tracing::debug!("Cached event {} -> {}", normalized, results[0]);
                    return Some(results);
                }
            }
        }

        // Fallback: search cached ABIs for matching event
        let topic_bytes: [u8; 32] =
            hex::decode(normalized.strip_prefix("0x").unwrap_or(&normalized))
                .ok()?
                .try_into()
                .ok()?;

        if let Some(sig) = self.cache.find_event_in_abis(&topic_bytes) {
            self.cache.set_event(&normalized, &sig);
            tracing::debug!("Found event {} in cached ABI -> {}", normalized, sig);
            return Some(vec![sig]);
        }

        // 4byte unreachable: an earlier answer is better than nothing
        if let Some(sig) = cached {
            return Some(vec![sig]);
        }
        if !answered_empty {
            return None;
        }

        // Nothing found anywhere - add to negative cache to avoid repeated lookups
        self.cache.set_not_found(&normalized);
        tracing::debug!("Event {} not found, added to negative cache", normalized);
        None
    }

    // ========================================================================
    // Token metadata via eth_call (our unique value-add)
    // ========================================================================

    /// Get token metadata via RPC calls (ERC20 standard methods)
    ///
    /// Uses Etherscan's eth_call proxy to fetch name(), symbol(), decimals()
    pub async fn get_token_metadata(&self, address: &str) -> Result<TokenMetadata> {
        let chain_id = self.chain.chain_id();

        // name() = 0x06fdde03
        // symbol() = 0x95d89b41
        // decimals() = 0x313ce567

        let name = self
            .eth_call(chain_id, address, "0x06fdde03")
            .await
            .ok()
            .and_then(|data| decode_string_from_hex(&data));

        let symbol = self
            .eth_call(chain_id, address, "0x95d89b41")
            .await
            .ok()
            .and_then(|data| decode_string_from_hex(&data));

        let decimals = self
            .eth_call(chain_id, address, "0x313ce567")
            .await
            .ok()
            .and_then(|data| decode_uint8_from_hex(&data));

        Ok(TokenMetadata {
            name,
            symbol,
            decimals,
        })
    }

    /// Call an Etherscan v2 API endpoint the explorer library does not cover
    /// and return its `result`.
    ///
    /// `params` are the query parameters besides `chainid` and `apikey`
    /// (e.g. `module` and `action`). "No transactions/records found" is an
    /// empty result, not an error. Errors never contain the API key.
    pub async fn explorer_get(
        &self,
        params: &[(&str, String)],
    ) -> std::result::Result<serde_json::Value, String> {
        let chain_id = self.chain.chain_id();
        super::support::ensure_etherscan_supported(chain_id).map_err(|e| e.to_string())?;

        let mut attempt = 0;
        loop {
            limiter::acquire().await;
            let mut request = self
                .http
                .get(ETHERSCAN_V2_API_URL)
                .query(&[("chainid", chain_id.to_string())])
                .query(params);
            if let Some(key) = &self.api_key {
                request = request.query(&[("apikey", key.as_str())]);
            }
            let response = request.send().await.map_err(|e| {
                crate::error::sanitize_error_message(&format!("request failed: {e}")).into_owned()
            })?;
            let json: serde_json::Value = response
                .json()
                .await
                .map_err(|e| format!("could not read the response: {e}"))?;
            match parse_explorer_response(json) {
                Err(e) if attempt < RATE_LIMIT_RETRIES && limiter::is_rate_limit_text(&e) => {
                    tokio::time::sleep(limiter::backoff(attempt)).await;
                    attempt += 1;
                }
                other => return other,
            }
        }
    }

    /// Make an eth_call via Etherscan proxy
    async fn eth_call(&self, chain_id: u64, to: &str, data: &str) -> Result<String> {
        super::support::ensure_etherscan_supported(chain_id)?;
        let encoded_to: Cow<str> = urlencoding_encode(to);
        let encoded_data: Cow<str> = urlencoding_encode(data);

        let base_url = format!(
            "https://api.etherscan.io/v2/api?chainid={}&module=proxy&action=eth_call&to={}&data={}&tag=latest",
            chain_id, encoded_to, encoded_data
        );

        let url = if let Some(key) = &self.api_key {
            let encoded_key: Cow<str> = urlencoding_encode(key);
            format!("{}&apikey={}", base_url, encoded_key)
        } else {
            base_url
        };

        limiter::acquire().await;
        let response = self.http.get(&url).send().await.map_err(|e| {
            AbiError::EtherscanFetch(format!(
                "eth_call failed: {}",
                crate::error::sanitize_error_message(&e.to_string())
            ))
        })?;

        let json: serde_json::Value = response.json().await.map_err(|e| {
            AbiError::EtherscanFetch(format!("Failed to parse eth_call response: {}", e))
        })?;

        // Result should be a hex string
        let result = json["result"]
            .as_str()
            .ok_or_else(|| AbiError::ParseError("Missing result in eth_call".to_string()))?;

        // Check for empty result (0x is empty, but 0x00 or 0x01 are valid)
        if result == "0x" {
            return Err(AbiError::ParseError("Empty eth_call result".to_string()).into());
        }

        Ok(result.to_string())
    }
}

/// The `result` of an Etherscan API response, or its error message.
fn parse_explorer_response(
    json: serde_json::Value,
) -> std::result::Result<serde_json::Value, String> {
    let status = json["status"].as_str().unwrap_or_default();
    let message = json["message"].as_str().unwrap_or_default();
    if status == "1" {
        return Ok(json["result"].clone());
    }
    let lower = message.to_ascii_lowercase();
    if lower.contains("no transactions found") || lower.contains("no records found") {
        return Ok(serde_json::Value::Array(Vec::new()));
    }
    let detail = match &json["result"] {
        serde_json::Value::String(text) => text.clone(),
        serde_json::Value::Null => String::new(),
        other => other.to_string(),
    };
    let text = match (message.is_empty(), detail.is_empty()) {
        (false, false) => format!("{message}: {detail}"),
        (false, true) => message.to_string(),
        (true, false) => detail,
        (true, true) => "the explorer returned an error with no message".to_string(),
    };
    Err(crate::error::sanitize_error_message(&text).into_owned())
}

#[cfg(test)]
mod explorer_response_tests {
    use super::parse_explorer_response;
    use serde_json::json;

    #[test]
    fn results_empty_lists_and_errors() {
        assert_eq!(
            parse_explorer_response(json!({"status": "1", "message": "OK", "result": [1]})),
            Ok(json!([1]))
        );
        assert_eq!(
            parse_explorer_response(
                json!({"status": "0", "message": "No transactions found", "result": []})
            ),
            Ok(json!([]))
        );
        let error = parse_explorer_response(json!({
            "status": "0", "message": "NOTOK",
            "result": "Sorry, it looks like you are trying to access an API Pro endpoint"
        }))
        .unwrap_err();
        assert!(error.starts_with("NOTOK: Sorry"), "{error}");
    }
}

/// Whether alloy-chains routes `chain`'s explorer API to Etherscan itself.
fn alloy_api_is_etherscan(chain: AlloyChain) -> bool {
    chain
        .named()
        .and_then(|named| named.etherscan_urls())
        .and_then(|(api, _)| reqwest_explorers::Url::parse(api).ok())
        .is_some_and(|url| url.host_str() == Some("api.etherscan.io"))
}

/// Whether alloy-chains' explorer API for `chain` is one Blockscout hosts
/// itself (`*.blockscout.com`), so Blockscout's multichain API serves it
fn alloy_api_is_hosted_blockscout(chain: AlloyChain) -> bool {
    chain
        .named()
        .and_then(|named| named.etherscan_urls())
        .and_then(|(api, _)| reqwest_explorers::Url::parse(api).ok())
        .and_then(|url| url.host_str().map(is_hosted_blockscout_host))
        .unwrap_or(false)
}

/// `blockscout.com` or a subdomain of it
fn is_hosted_blockscout_host(host: &str) -> bool {
    let host = host.to_ascii_lowercase();
    host == "blockscout.com" || host.ends_with(".blockscout.com")
}

/// Whether an explorer error is a rate limit worth waiting out. The
/// library reports one as `RateLimitExceeded`, as an error response, or (when
/// it expected ABI JSON or a source list and got the limit message) as a
/// parse error whose content is that message
fn is_rate_limit(err: &EtherscanError) -> bool {
    match err {
        EtherscanError::RateLimitExceeded => true,
        EtherscanError::ErrorResponse {
            message, result, ..
        } => limiter::is_rate_limit_text(&format!(
            "{message} {}",
            result.as_deref().unwrap_or_default()
        )),
        EtherscanError::Serde { content, .. } => limiter::is_rate_limit_text(content),
        other => limiter::is_rate_limit_text(&other.to_string()),
    }
}

/// Retries after a rate-limit answer (so up to five requests)
const RATE_LIMIT_RETRIES: u32 = 4;

/// Run an explorer request in this machine's explorer request pacing
/// (`limiter`), retrying with growing waits (1, 2, 4, 8 s plus jitter) when
/// it is still rate limited
async fn with_rate_limit_retry<T, F, Fut>(mut request: F) -> std::result::Result<T, EtherscanError>
where
    F: FnMut() -> Fut,
    Fut: std::future::Future<Output = std::result::Result<T, EtherscanError>>,
{
    for attempt in 0..RATE_LIMIT_RETRIES {
        limiter::acquire().await;
        match request().await {
            Err(err) if is_rate_limit(&err) => {
                tokio::time::sleep(limiter::backoff(attempt)).await;
            }
            other => return other,
        }
    }
    limiter::acquire().await;
    request().await
}

/// The error to report when Etherscan failed and the fallback found
/// nothing. "Not verified" is reported only when Etherscan said so and every
/// fallback answered; when a fallback could not be asked, a "not verified"
/// from Etherscan alone becomes a fetch error that says verification is
/// unconfirmed (the explorer can answer that way for a contract it has, and
/// a throttled fallback proves nothing)
fn fallback_error(err: crate::error::Error, fallback: fallback::Fallback) -> crate::error::Error {
    match (&err, fallback) {
        (
            crate::error::Error::Abi(AbiError::ContractNotVerified(address)),
            fallback::Fallback::Unavailable(why),
        ) => AbiError::EtherscanFetch(format!(
            "Etherscan has no verified source for {address}, and the other verifiers could not be checked ({why}); verification status unconfirmed, try again"
        ))
        .into(),
        _ => err,
    }
}

fn parse_address(address: &str) -> Result<Address> {
    Address::from_str(address)
        .map_err(|e| AbiError::ParseError(format!("Invalid address {}: {}", address, e)).into())
}

/// Convert a foundry-block-explorers error into an [`AbiError`].
///
/// Keeps the "not verified" case distinct, calls out plan restrictions via
/// [`describe_etherscan_error`], and strips API keys from transport errors.
fn map_etherscan_error(err: EtherscanError, address: &str) -> AbiError {
    match err {
        EtherscanError::ContractCodeNotVerified(_) => {
            AbiError::ContractNotVerified(address.to_string())
        }
        EtherscanError::ErrorResponse {
            message, result, ..
        } => AbiError::EtherscanFetch(describe_etherscan_error(
            &message,
            &truncate(result.as_deref().unwrap_or("Unknown error")),
        )),
        // `contract_abi` reports a `status: "0"` reply whose result is not ABI
        // JSON (e.g. a plan restriction) as a deserialization error.
        EtherscanError::Serde { content, .. }
            if serde_json::from_str::<serde_json::Value>(&content).is_err() =>
        {
            AbiError::EtherscanFetch(describe_etherscan_error("NOTOK", &truncate(&content)))
        }
        EtherscanError::Serde { error, .. } => {
            AbiError::ParseError(format!("Unexpected Etherscan response: {}", error))
        }
        other => AbiError::EtherscanFetch(sanitize_error_message(&other.to_string()).into_owned()),
    }
}

fn truncate(text: &str) -> Cow<'_, str> {
    match text.char_indices().nth(MAX_ERROR_CONTENT) {
        Some((i, _)) => Cow::Owned(format!("{}...", &text[..i])),
        None => Cow::Borrowed(text),
    }
}

// Allow accessing inner client methods directly
impl std::ops::Deref for Client {
    type Target = EtherscanClient;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

// Tests for decode_* functions are in utils.rs

#[cfg(test)]
mod tests {
    use super::*;

    const ADDR: &str = "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48";

    fn serde_error(content: &str) -> EtherscanError {
        let error = serde_json::from_str::<JsonAbi>(content).unwrap_err();
        EtherscanError::Serde {
            error,
            content: content.to_string(),
        }
    }

    /// Etherscan's "not verified" stands only when every fallback answered;
    /// with one unreachable (rate limit, timeout) it is an unconfirmed fetch
    /// error, never `not_verified`
    #[test]
    fn unreachable_fallback_does_not_confirm_not_verified() {
        use crate::agent_output::ErrorCode;
        let nv = || crate::error::Error::from(AbiError::ContractNotVerified(ADDR.into()));
        let err = fallback_error(
            nv(),
            fallback::Fallback::Unavailable("Sourcify: HTTP 429".into()),
        );
        let crate::error::Error::Abi(abi) = &err else {
            panic!("{err:?}")
        };
        assert!(matches!(abi, AbiError::EtherscanFetch(_)), "{abi:?}");
        assert_ne!(abi.code(), ErrorCode::NotVerified);
        assert!(err.to_string().contains("unconfirmed"), "{err}");
        let err = fallback_error(nv(), fallback::Fallback::NotVerified);
        assert!(matches!(
            err,
            crate::error::Error::Abi(AbiError::ContractNotVerified(_))
        ));
    }

    #[test]
    fn not_verified_keeps_input_address() {
        let err = map_etherscan_error(EtherscanError::ContractCodeNotVerified(Address::ZERO), ADDR);
        assert!(matches!(err, AbiError::ContractNotVerified(a) if a == ADDR));
    }

    #[test]
    fn plan_restriction_is_called_out() {
        let text = "Free API access is not supported for this chain. Please upgrade your api plan for full chain coverage. https://etherscan.io/apis";

        // getabi: status 0 with a non-JSON result string
        let err = map_etherscan_error(serde_error(text), ADDR).to_string();
        assert!(err.contains("Etherscan plan restriction"), "{err}");

        // getsourcecode / getcontractcreation: error response
        let err = map_etherscan_error(
            EtherscanError::ErrorResponse {
                status: "0".into(),
                message: "NOTOK".into(),
                result: Some(text.into()),
            },
            ADDR,
        )
        .to_string();
        assert!(err.contains("Etherscan plan restriction"), "{err}");
    }

    #[test]
    fn rate_limits_are_recognised_for_retry() {
        assert!(is_rate_limit(&EtherscanError::RateLimitExceeded));
        assert!(is_rate_limit(&EtherscanError::ErrorResponse {
            status: "0".into(),
            message: "NOTOK".into(),
            result: Some("Max calls per sec rate limit reached (3/sec)".into()),
        }));
        assert!(!is_rate_limit(&EtherscanError::ContractCodeNotVerified(
            Address::ZERO
        )));
        // getabi / getsourcecode answer the limit with a plain string where
        // the library expects ABI JSON or a list: a parse error
        assert!(is_rate_limit(&serde_error(
            "Max calls per sec rate limit reached (3/sec)"
        )));
        assert!(!is_rate_limit(&serde_error("Invalid API Key")));
    }

    #[tokio::test(start_paused = true)]
    async fn retry_stops_after_five_tries() {
        let mut calls = 0;
        let result: std::result::Result<(), _> = with_rate_limit_retry(|| {
            calls += 1;
            async { Err(EtherscanError::RateLimitExceeded) }
        })
        .await;
        assert!(result.is_err());
        assert_eq!(calls, 5);
    }

    #[test]
    fn rate_limit_is_an_error() {
        let err = map_etherscan_error(EtherscanError::RateLimitExceeded, ADDR);
        assert!(matches!(err, AbiError::EtherscanFetch(m) if m.contains("Rate limit")));
    }

    #[test]
    fn long_responses_are_truncated() {
        let html = format!("<html>{}</html>", "x".repeat(5000));
        let err = map_etherscan_error(serde_error(&html), ADDR).to_string();
        assert!(err.len() < 600, "{}", err.len());
    }

    #[test]
    fn etherscan_key_only_for_etherscan_hosts() {
        assert!(alloy_api_is_etherscan(AlloyChain::from_id(1)));
        assert!(alloy_api_is_etherscan(AlloyChain::from_id(43114)));
        // Metis routes to Routescan, zkSync Era to its own explorer
        assert!(!alloy_api_is_etherscan(AlloyChain::from_id(1088)));
        assert!(!alloy_api_is_etherscan(AlloyChain::from_id(324)));
    }

    #[test]
    fn hosted_blockscout_is_told_apart_from_self_hosted() {
        assert!(is_hosted_blockscout_host("soneium.blockscout.com"));
        assert!(is_hosted_blockscout_host("blockscout.com"));
        assert!(!is_hosted_blockscout_host("blockscout.lisk.com"));
        assert!(!is_hosted_blockscout_host("blockscout.polkadot.io"));
        assert!(!is_hosted_blockscout_host("notblockscout.com"));
        assert!(!alloy_api_is_hosted_blockscout(AlloyChain::from_id(1)));
    }

    #[test]
    fn unnamed_chain_falls_back_to_multichain_endpoint() {
        let client = Client::with_cache(
            Chain::Custom(999_999_001),
            None,
            Arc::new(SignatureCache::with_path(
                std::env::temp_dir().join("ethcli-test-unnamed-chain-cache.json"),
            )),
        )
        .unwrap();
        assert_eq!(
            client.inner().etherscan_api_url().as_str(),
            "https://api.etherscan.io/v2/api?chainid=999999001"
        );
    }
}
