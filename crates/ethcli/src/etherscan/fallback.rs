//! Verified source and ABI from Sourcify and Blockscout
//!
//! Used when Etherscan does not have a contract verified, or cannot be used
//! (no key, plan restriction, rate limit, unsupported chain). Sourcify serves
//! every chain it verifies on. Blockscout is asked through its multichain API
//! (`api.blockscout.com`) when the user sets `BLOCKSCOUT_API_KEY`, and through
//! the keyless per-chain hosts listed in [`blockscout_host`] otherwise, or
//! when the multichain API gives no usable answer.

use alloy::json_abi::JsonAbi;
use foundry_block_explorers::contract::{Metadata, SourceCodeEntry, SourceCodeMetadata};
use std::collections::HashMap;
use std::time::Duration;

const SOURCIFY_API: &str = "https://sourcify.dev/server/v2/contract";

/// User-Agent sent to Sourcify and Blockscout, so they can tell ethcli apart
pub const USER_AGENT: &str = concat!("ethcli/", env!("CARGO_PKG_VERSION"));

/// Blockscout's multichain API (needs a key from dev.blockscout.com)
pub const BLOCKSCOUT_PRO_API: &str = "https://api.blockscout.com";

/// Longest `Retry-After` waited out before the single retry; a longer one
/// is reported instead
const MAX_RETRY_AFTER: Duration = Duration::from_secs(10);

/// Wait before the retry when the answer gives no `Retry-After`
const DEFAULT_RETRY_WAIT: Duration = Duration::from_millis(1500);

/// Where a contract's verified source or ABI came from
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Origin {
    Etherscan,
    /// Sourcify, with its match kind (`exact_match` or `match`)
    Sourcify(String),
    /// Blockscout, with the host used and the match type
    /// (`exact`/`partial`/`unknown`)
    Blockscout(String, String),
}

impl Origin {
    /// How the verified source matches the deployed code: `exact` (code and
    /// metadata hash), `partial` (code only), `unknown`, or `not_reported`
    /// (Etherscan does not say)
    pub fn match_type(&self) -> &str {
        match self {
            Origin::Etherscan => "not_reported",
            Origin::Sourcify(kind) => match kind.as_str() {
                "exact_match" => "exact",
                "match" => "partial",
                _ => "unknown",
            },
            Origin::Blockscout(_, kind) => kind,
        }
    }
}

impl std::fmt::Display for Origin {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Origin::Etherscan => write!(f, "Etherscan"),
            Origin::Sourcify(kind) => write!(f, "Sourcify ({kind})"),
            Origin::Blockscout(host, kind) => write!(f, "Blockscout ({host}, {kind} match)"),
        }
    }
}

/// A verified contract found outside Etherscan
#[derive(Debug, Clone)]
pub struct Verified {
    pub origin: Origin,
    pub abi: JsonAbi,
    pub name: String,
    pub compiler_version: String,
    pub optimization_used: bool,
    pub runs: u64,
    pub evm_version: String,
    pub sources: HashMap<String, String>,
    /// The verifier's compiler settings (solc standard-JSON `settings`:
    /// optimizer, evmVersion, viaIR, libraries), when it gives them
    pub settings: Option<serde_json::Value>,
}

impl Verified {
    /// The same shape Etherscan's `getsourcecode` gives, so callers handle
    /// every origin the same way
    pub fn to_metadata(&self) -> Metadata {
        let sources = self
            .sources
            .iter()
            .map(|(path, content)| (path.clone(), SourceCodeEntry::from(content.clone())))
            .collect();
        let source_code = match &self.settings {
            Some(settings) => SourceCodeMetadata::Metadata {
                language: None,
                sources,
                settings: Some(settings.clone()),
            },
            None => SourceCodeMetadata::Sources(sources),
        };
        Metadata {
            source_code,
            abi: serde_json::to_string(&self.abi).unwrap_or_default(),
            contract_name: self.name.clone(),
            compiler_version: self.compiler_version.clone(),
            optimization_used: u64::from(self.optimization_used),
            runs: self.runs,
            constructor_arguments: Default::default(),
            evm_version: self.evm_version.clone(),
            library: String::new(),
            license_type: String::new(),
            proxy: 0,
            implementation: None,
            swarm_source: String::new(),
        }
    }
}

/// Blockscout hosts whose public API answers scripted requests
fn blockscout_host(chain_id: u64) -> Option<&'static str> {
    match chain_id {
        1 => Some("eth.blockscout.com"),
        10 => Some("explorer.optimism.io"),
        _ => None,
    }
}

async fn get_json(http: &reqwest::Client, url: &str) -> Option<serde_json::Value> {
    match fetch_json(http, url).await {
        Fetched::Json(v) => Some(v),
        _ => None,
    }
}

/// What a verifier answered
enum Fetched {
    Json(serde_json::Value),
    /// HTTP 404: it has no record of the address
    NotFound,
    /// A 4xx answer other than 404 and 429 (bad request, key refused, plan
    /// limit): not retried
    Refused {
        status: u16,
        text: String,
    },
    /// No usable answer (rate limit, timeout, server error): says nothing
    /// about whether the contract is verified
    Unavailable(String),
}

/// GET a verifier URL, retrying once after a rate-limit (429) or server
/// error answer. A 429 with `Retry-After` is waited out when it is at most
/// [`MAX_RETRY_AFTER`], else reported without a retry.
async fn fetch_json(http: &reqwest::Client, url: &str) -> Fetched {
    fetch_json_keyed(http, url, None).await
}

/// [`fetch_json`] with an optional `apikey` query parameter. The key is
/// never put in an error message: request errors are reduced to "timed
/// out" / "request failed" because reqwest's own text includes the URL.
async fn fetch_json_keyed(http: &reqwest::Client, url: &str, key: Option<&str>) -> Fetched {
    let mut last = String::new();
    let mut wait = None;
    for attempt in 0..2 {
        if attempt > 0 {
            match wait.take() {
                Some(w) => tokio::time::sleep(w).await,
                None => return Fetched::Unavailable(last),
            }
        }
        let mut request = http
            .get(url)
            .header(reqwest::header::USER_AGENT, USER_AGENT)
            .timeout(Duration::from_secs(20));
        if let Some(key) = key {
            request = request.query(&[("apikey", key)]);
        }
        let response = match request.send().await {
            Ok(r) => r,
            Err(e) => {
                last = if e.is_timeout() {
                    "timed out".into()
                } else {
                    "request failed".into()
                };
                wait = Some(DEFAULT_RETRY_WAIT);
                continue;
            }
        };
        let status = response.status();
        if status == reqwest::StatusCode::NOT_FOUND {
            return Fetched::NotFound;
        }
        if !status.is_success() {
            last = format!("HTTP {status}");
            if status == reqwest::StatusCode::TOO_MANY_REQUESTS {
                match retry_after(response.headers()) {
                    Some(w) if w > MAX_RETRY_AFTER => {
                        return Fetched::Unavailable(format!(
                            "{last}, retry after {} s",
                            w.as_secs()
                        ))
                    }
                    Some(w) => wait = Some(w.max(Duration::from_millis(500))),
                    None => wait = Some(DEFAULT_RETRY_WAIT),
                }
                continue;
            }
            if status.is_server_error() {
                wait = Some(DEFAULT_RETRY_WAIT);
                continue;
            }
            return Fetched::Refused {
                status: status.as_u16(),
                text: last,
            };
        }
        return match response.json().await {
            Ok(v) => Fetched::Json(v),
            Err(_) => Fetched::Unavailable("unreadable response".into()),
        };
    }
    Fetched::Unavailable(last)
}

/// `Retry-After` in seconds (the HTTP-date form is not used by these APIs
/// and is ignored)
fn retry_after(headers: &reqwest::header::HeaderMap) -> Option<Duration> {
    headers
        .get(reqwest::header::RETRY_AFTER)?
        .to_str()
        .ok()?
        .trim()
        .parse::<u64>()
        .ok()
        .map(Duration::from_secs)
}

/// Parse a Sourcify v2 `contract` response
pub fn parse_sourcify(value: &serde_json::Value) -> Option<Verified> {
    let kind = value["match"].as_str()?.to_string();
    let abi: JsonAbi = serde_json::from_value(value["abi"].clone()).ok()?;
    let compilation = &value["compilation"];
    let settings = &compilation["compilerSettings"];
    let sources = value["sources"]
        .as_object()?
        .iter()
        .filter_map(|(path, entry)| Some((path.clone(), entry["content"].as_str()?.to_string())))
        .collect();
    Some(Verified {
        origin: Origin::Sourcify(kind),
        abi,
        name: compilation["name"].as_str().unwrap_or_default().to_string(),
        compiler_version: compilation["compilerVersion"]
            .as_str()
            .unwrap_or_default()
            .to_string(),
        optimization_used: settings["optimizer"]["enabled"].as_bool().unwrap_or(false),
        runs: settings["optimizer"]["runs"].as_u64().unwrap_or(0),
        evm_version: settings["evmVersion"]
            .as_str()
            .unwrap_or("default")
            .to_string(),
        sources,
        settings: settings.is_object().then(|| settings.clone()),
    })
}

/// Parse a Blockscout v2 `smart-contracts` response
pub fn parse_blockscout(value: &serde_json::Value, host: &str) -> Option<Verified> {
    if value["is_verified"].as_bool() != Some(true) {
        return None;
    }
    let abi: JsonAbi = serde_json::from_value(value["abi"].clone()).ok()?;
    let name = value["name"].as_str().unwrap_or_default().to_string();
    let mut sources = HashMap::new();
    if let Some(code) = value["source_code"].as_str() {
        let path = value["file_path"]
            .as_str()
            .filter(|p| !p.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| format!("{name}.sol"));
        sources.insert(path, code.to_string());
    }
    for extra in value["additional_sources"].as_array().into_iter().flatten() {
        if let (Some(path), Some(code)) =
            (extra["file_path"].as_str(), extra["source_code"].as_str())
        {
            sources.insert(path.to_string(), code.to_string());
        }
    }
    Some(Verified {
        origin: Origin::Blockscout(host.to_string(), blockscout_match_type(value).match_type),
        abi,
        name,
        compiler_version: value["compiler_version"]
            .as_str()
            .unwrap_or_default()
            .to_string(),
        optimization_used: value["optimization_enabled"].as_bool().unwrap_or(false),
        runs: value["optimization_runs"].as_u64().unwrap_or(0),
        evm_version: value["evm_version"]
            .as_str()
            .unwrap_or("default")
            .to_string(),
        sources,
        settings: value["compiler_settings"]
            .is_object()
            .then(|| value["compiler_settings"].clone()),
    })
}

/// What the Sourcify / Blockscout lookup found
#[derive(Debug)]
pub enum Fallback {
    Found(Box<Verified>),
    /// Every verifier asked answered, and none has it verified
    NotVerified,
    /// At least one verifier gave no usable answer and none has it: whether
    /// it is verified is unknown. The text says which and why
    Unavailable(String),
}

/// Look the contract up on Sourcify, then Blockscout
pub async fn find_verified(http: &reqwest::Client, chain_id: u64, address: &str) -> Fallback {
    let mut unavailable = Vec::new();
    let url = format!("{SOURCIFY_API}/{chain_id}/{address}?fields=abi,sources,compilation");
    match fetch_json(http, &url).await {
        Fetched::Json(v) => {
            if let Some(found) = parse_sourcify(&v) {
                return Fallback::Found(Box::new(found));
            }
            // Verified, but the answer could not be read: not a "no"
            if v["match"].is_string() {
                unavailable.push("Sourcify: verified, but its answer could not be read".into());
            }
        }
        Fetched::NotFound => {}
        Fetched::Refused { text: why, .. } | Fetched::Unavailable(why) => {
            unavailable.push(format!("Sourcify: {why}"))
        }
    }
    if let Some((host, _, fetched)) = blockscout_fetch(http, chain_id, address).await {
        match fetched {
            Fetched::Json(v) => {
                if let Some(found) = parse_blockscout(&v, &host) {
                    return Fallback::Found(Box::new(found));
                }
                // No verification keys at all, or verified with an answer
                // that could not be read (an ABI that does not parse), is
                // not a "no"
                match v["is_verified"].as_bool() {
                    None if !v.is_null() => {
                        unavailable.push("Blockscout: no verification status in its answer".into())
                    }
                    Some(true) => unavailable
                        .push("Blockscout: verified, but its answer could not be read".into()),
                    _ => {}
                }
            }
            Fetched::NotFound => {}
            Fetched::Refused { text: why, .. } | Fetched::Unavailable(why) => {
                unavailable.push(format!("Blockscout: {why}"))
            }
        }
    }
    if unavailable.is_empty() {
        Fallback::NotVerified
    } else {
        Fallback::Unavailable(unavailable.join("; "))
    }
}

/// What Sourcify said about a contract's storage layout
#[derive(Debug)]
pub enum LayoutLookup {
    /// The `storageLayout` object
    Found(serde_json::Value),
    /// Verified, but Sourcify has no layout for it (older compilers, Vyper)
    NoLayout,
    /// Not verified on Sourcify
    NotVerified,
    /// Sourcify did not answer usefully
    Unavailable(String),
}

/// Fetch a contract's compiler storage layout from Sourcify
pub async fn storage_layout(http: &reqwest::Client, chain_id: u64, address: &str) -> LayoutLookup {
    let url = format!("{SOURCIFY_API}/{chain_id}/{address}?fields=storageLayout");
    let response = match http
        .get(&url)
        .header(reqwest::header::USER_AGENT, USER_AGENT)
        .timeout(Duration::from_secs(20))
        .send()
        .await
    {
        Ok(r) => r,
        Err(e) => return LayoutLookup::Unavailable(format!("request failed: {e}")),
    };
    if response.status() == reqwest::StatusCode::NOT_FOUND {
        return LayoutLookup::NotVerified;
    }
    if !response.status().is_success() {
        return LayoutLookup::Unavailable(format!("HTTP {}", response.status()));
    }
    match response.json::<serde_json::Value>().await {
        Ok(v) if v["storageLayout"].is_object() => LayoutLookup::Found(v["storageLayout"].clone()),
        Ok(v) if v["match"].is_null() => LayoutLookup::NotVerified,
        Ok(_) => LayoutLookup::NoLayout,
        Err(e) => LayoutLookup::Unavailable(format!("bad response: {e}")),
    }
}

/// Sourcify server base URL (`SOURCIFY_SERVER_URL` overrides it, for tests
/// against a mock server)
pub fn sourcify_base() -> String {
    std::env::var("SOURCIFY_SERVER_URL")
        .ok()
        .filter(|u| !u.is_empty())
        .map(|u| u.trim_end_matches('/').to_string())
        .unwrap_or_else(|| "https://sourcify.dev/server".to_string())
}

/// One Blockscout endpoint to ask
struct BlockscoutTarget {
    /// Base URL, without any key
    base: String,
    /// Host shown to the user
    label: String,
    /// `apikey` for the multichain API
    key: Option<String>,
}

/// The user's Blockscout API key (`BLOCKSCOUT_API_KEY`), from
/// dev.blockscout.com. ethcli never ships one: the terms forbid embedding
/// keys in public code.
pub fn blockscout_api_key() -> Option<String> {
    std::env::var("BLOCKSCOUT_API_KEY")
        .ok()
        .map(|k| k.trim().to_string())
        .filter(|k| !k.is_empty())
}

/// Where to ask Blockscout for a chain, in order: the multichain API when a
/// key is set, then the keyless per-chain host. `BLOCKSCOUT_BASE_URL`
/// replaces both (tests against a mock server).
fn blockscout_targets(chain_id: u64) -> Vec<BlockscoutTarget> {
    let override_base = std::env::var("BLOCKSCOUT_BASE_URL")
        .ok()
        .filter(|u| !u.is_empty());
    targets_for(
        chain_id,
        override_base.as_deref(),
        blockscout_api_key(),
        BLOCKSCOUT_PRO_API,
    )
}

fn targets_for(
    chain_id: u64,
    override_base: Option<&str>,
    key: Option<String>,
    pro_api: &str,
) -> Vec<BlockscoutTarget> {
    if let Some(url) = override_base {
        let base = url.trim_end_matches('/').to_string();
        let label = base
            .split_once("://")
            .map_or(base.as_str(), |(_, rest)| rest)
            .to_string();
        return vec![BlockscoutTarget {
            base,
            label,
            key: None,
        }];
    }
    let mut targets = Vec::new();
    if let Some(key) = key {
        let pro_api = pro_api.trim_end_matches('/');
        targets.push(BlockscoutTarget {
            base: format!("{pro_api}/{chain_id}"),
            label: pro_api
                .split_once("://")
                .map_or(pro_api, |(_, rest)| rest)
                .to_string(),
            key: Some(key),
        });
    }
    if let Some(host) = blockscout_host(chain_id) {
        targets.push(BlockscoutTarget {
            base: format!("https://{host}"),
            label: host.into(),
            key: None,
        });
    }
    targets
}

/// GET Blockscout's `smart-contracts` record for `address`. Returns the host
/// label and base URL that answered, or `None` when the chain has no
/// usable Blockscout.
///
/// When the multichain API gives no record (404) or no usable answer and a
/// keyless host exists for the chain, that host is asked instead. When the
/// multichain API is the only option, a refusal other than a rejected key
/// (401/403) is taken to mean it does not serve the chain on this plan.
async fn blockscout_fetch(
    http: &reqwest::Client,
    chain_id: u64,
    address: &str,
) -> Option<(String, String, Fetched)> {
    fetch_from_targets(http, blockscout_targets(chain_id), address).await
}

async fn fetch_from_targets(
    http: &reqwest::Client,
    targets: Vec<BlockscoutTarget>,
    address: &str,
) -> Option<(String, String, Fetched)> {
    let count = targets.len();
    for (i, target) in targets.into_iter().enumerate() {
        let url = format!("{}/api/v2/smart-contracts/{address}", target.base);
        let fetched = fetch_json_keyed(http, &url, target.key.as_deref()).await;
        let has_next = i + 1 < count;
        if target.key.is_some() {
            match fetched {
                Fetched::Json(_) => {}
                _ if has_next => {
                    tracing::debug!("Blockscout multichain API gave no record; trying the public host");
                    continue;
                }
                Fetched::Refused { status, text } if status == 401 || status == 403 => {
                    return Some((
                        target.label,
                        target.base,
                        Fetched::Unavailable(format!(
                            "{text}: BLOCKSCOUT_API_KEY was refused (check the key at dev.blockscout.com)"
                        )),
                    ))
                }
                Fetched::Refused { .. } => return None,
                _ => {}
            }
        }
        return Some((target.label, target.base, fetched));
    }
    None
}

/// How a verified contract matched its source, from one verifier
#[derive(Debug, Clone, serde::Serialize)]
pub struct VerificationMatch {
    /// `sourcify` or `blockscout`
    pub source: String,
    /// `exact` (bytecode and metadata hash match), `partial` (bytecode
    /// matches, metadata differs), `not_verified` or `unknown`
    pub match_type: String,
    /// The verifier's own fields, unchanged
    pub detail: serde_json::Value,
}

/// Classify a Sourcify v2 `contract` response (`match`, `runtimeMatch`,
/// `creationMatch`)
pub fn sourcify_match_type(value: &serde_json::Value) -> VerificationMatch {
    let kind = match value["match"].as_str() {
        Some("exact_match") => "exact",
        Some("match") => "partial",
        Some(_) => "unknown",
        None => "not_verified",
    };
    VerificationMatch {
        source: "sourcify".into(),
        match_type: kind.into(),
        detail: serde_json::json!({
            "match": value["match"],
            "runtimeMatch": value["runtimeMatch"],
            "creationMatch": value["creationMatch"],
        }),
    }
}

/// Classify a Blockscout v2 `smart-contracts` response. Blockscout leaves
/// the verification keys out for unverified contracts, so missing is
/// `unknown`, not `not_verified`.
pub fn blockscout_match_type(value: &serde_json::Value) -> VerificationMatch {
    let kind = match (
        value["is_verified"].as_bool(),
        value["is_fully_verified"].as_bool(),
        value["is_partially_verified"].as_bool(),
    ) {
        (Some(true), Some(true), _) => "exact",
        (Some(true), _, Some(true)) => "partial",
        (Some(true), _, _) => "unknown",
        (Some(false), _, _) => "not_verified",
        (None, ..) => "unknown",
    };
    VerificationMatch {
        source: "blockscout".into(),
        match_type: kind.into(),
        detail: serde_json::json!({
            "is_verified": value["is_verified"],
            "is_fully_verified": value["is_fully_verified"],
            "is_partially_verified": value["is_partially_verified"],
            "is_verified_via_eth_bytecode_db": value["is_verified_via_eth_bytecode_db"],
            "is_verified_via_sourcify": value["is_verified_via_sourcify"],
            "verified_twin_address_hash": value["verified_twin_address_hash"],
        }),
    }
}

/// Sourcify's verdict for an address (`None` when Sourcify did not answer)
pub async fn sourcify_lookup(
    http: &reqwest::Client,
    chain_id: u64,
    address: &str,
) -> Option<VerificationMatch> {
    let url = format!("{}/v2/contract/{chain_id}/{address}", sourcify_base());
    let response = http
        .get(&url)
        .header(reqwest::header::USER_AGENT, USER_AGENT)
        .timeout(Duration::from_secs(20))
        .send()
        .await
        .ok()?;
    if response.status() == reqwest::StatusCode::NOT_FOUND {
        return Some(sourcify_match_type(&serde_json::Value::Null));
    }
    if !response.status().is_success() {
        return None;
    }
    let value: serde_json::Value = response.json().await.ok()?;
    Some(sourcify_match_type(&value))
}

/// Blockscout's `smart-contracts` record, with the base URL used (`None` on
/// a chain without a usable Blockscout, or when it did not answer). The base
/// URL never carries the API key.
pub async fn blockscout_lookup(
    http: &reqwest::Client,
    chain_id: u64,
    address: &str,
) -> Option<(String, serde_json::Value)> {
    match blockscout_fetch(http, chain_id, address).await? {
        (_, base, Fetched::Json(value)) => Some((base, value)),
        _ => None,
    }
}

/// Ask Sourcify to verify `address` against contracts whose runtime code is
/// similar. This WRITES: on success Sourcify publishes a verified match for
/// the address. Returns the job, polled for up to `wait`.
pub async fn sourcify_submit_similarity(
    http: &reqwest::Client,
    chain_id: u64,
    address: &str,
    wait: Duration,
) -> Result<serde_json::Value, String> {
    let base = sourcify_base();
    let url = format!("{base}/v2/verify/similarity/{chain_id}/{address}");
    let response = http
        .post(&url)
        .header(reqwest::header::USER_AGENT, USER_AGENT)
        .json(&serde_json::json!({}))
        .timeout(Duration::from_secs(30))
        .send()
        .await
        .map_err(|e| format!("request failed: {e}"))?;
    let status = response.status();
    let body: serde_json::Value = response.json().await.unwrap_or(serde_json::Value::Null);
    if !status.is_success() {
        let message = body["message"]
            .as_str()
            .or(body["customCode"].as_str())
            .unwrap_or("no message");
        return Err(format!("Sourcify answered HTTP {status}: {message}"));
    }
    let Some(id) = body["verificationId"].as_str().map(str::to_string) else {
        return Ok(body);
    };
    let deadline = std::time::Instant::now() + wait;
    let mut job = body;
    while std::time::Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(1500)).await;
        let Some(v) = get_json(http, &format!("{base}/v2/verify/{id}")).await else {
            continue;
        };
        job = v;
        if job["isJobCompleted"].as_bool() == Some(true) {
            break;
        }
    }
    job["verificationId"] = serde_json::json!(id);
    Ok(job)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::matchers::{header, method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    const ADDR: &str = "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48";

    fn verified() -> serde_json::Value {
        json!({"is_verified": true, "is_fully_verified": true, "name": "X", "abi": []})
    }

    #[test]
    fn targets_put_the_keyed_api_first_and_keep_the_public_host() {
        let t = targets_for(1, None, Some("k".into()), "https://api.blockscout.com");
        assert_eq!(t.len(), 2);
        assert_eq!(t[0].base, "https://api.blockscout.com/1");
        assert_eq!(t[0].label, "api.blockscout.com");
        assert_eq!(t[0].key.as_deref(), Some("k"));
        assert_eq!(t[1].base, "https://eth.blockscout.com");
        assert!(t[1].key.is_none());
        // Any chain with a key; none without one where no public host is known
        assert_eq!(
            targets_for(100, None, Some("k".into()), "https://api.blockscout.com").len(),
            1
        );
        assert!(targets_for(100, None, None, "https://api.blockscout.com").is_empty());
        // The override replaces both and never carries the key
        let t = targets_for(1, Some("http://127.0.0.1:9/"), Some("k".into()), "x");
        assert_eq!(t.len(), 1);
        assert!(t[0].key.is_none());
        assert_eq!(t[0].label, "127.0.0.1:9");
    }

    #[test]
    fn retry_after_seconds() {
        let mut h = reqwest::header::HeaderMap::new();
        assert_eq!(retry_after(&h), None);
        h.insert(reqwest::header::RETRY_AFTER, "3".parse().unwrap());
        assert_eq!(retry_after(&h), Some(Duration::from_secs(3)));
        h.insert(
            reqwest::header::RETRY_AFTER,
            "Wed, 21 Oct 2015 07:28:00 GMT".parse().unwrap(),
        );
        assert_eq!(retry_after(&h), None);
    }

    fn target(server: &MockServer, key: Option<&str>) -> BlockscoutTarget {
        BlockscoutTarget {
            base: server.uri(),
            label: "mock".into(),
            key: key.map(str::to_string),
        }
    }

    #[tokio::test]
    async fn keyed_api_sends_key_and_user_agent() {
        let pro = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path(format!("/api/v2/smart-contracts/{ADDR}")))
            .and(query_param("apikey", "secret"))
            .and(header("user-agent", USER_AGENT))
            .respond_with(ResponseTemplate::new(200).set_body_json(verified()))
            .expect(1)
            .mount(&pro)
            .await;
        let http = reqwest::Client::new();
        let got = fetch_from_targets(&http, vec![target(&pro, Some("secret"))], ADDR).await;
        assert!(matches!(got, Some((_, _, Fetched::Json(_)))));
    }

    #[tokio::test]
    async fn keyed_api_failure_falls_back_to_public_host_without_the_key() {
        let pro = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(402))
            .mount(&pro)
            .await;
        let public = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path(format!("/api/v2/smart-contracts/{ADDR}")))
            .respond_with(ResponseTemplate::new(200).set_body_json(verified()))
            .mount(&public)
            .await;
        let http = reqwest::Client::new();
        let got = fetch_from_targets(
            &http,
            vec![target(&pro, Some("secret")), target(&public, None)],
            ADDR,
        )
        .await;
        assert!(matches!(got, Some((_, _, Fetched::Json(_)))));
        let requests = public.received_requests().await.unwrap();
        assert!(requests.iter().all(|r| !r.url.as_str().contains("secret")));
    }

    #[tokio::test]
    async fn rejected_key_is_reported_without_the_key() {
        let pro = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(401))
            .mount(&pro)
            .await;
        let http = reqwest::Client::new();
        match fetch_from_targets(&http, vec![target(&pro, Some("secret"))], ADDR).await {
            Some((_, _, Fetched::Unavailable(why))) => {
                assert!(why.contains("BLOCKSCOUT_API_KEY"), "{why}");
                assert!(!why.contains("secret"), "{why}");
            }
            _ => panic!("expected unavailable"),
        }
        // A plan or chain refusal with no public host: no usable Blockscout
        let pro = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(400))
            .mount(&pro)
            .await;
        assert!(
            fetch_from_targets(&http, vec![target(&pro, Some("k"))], ADDR)
                .await
                .is_none()
        );
    }

    #[tokio::test]
    async fn long_retry_after_is_reported_not_waited() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(429).insert_header("retry-after", "120"))
            .expect(1)
            .mount(&server)
            .await;
        let http = reqwest::Client::new();
        let url = format!("{}/x", server.uri());
        match fetch_json(&http, &url).await {
            Fetched::Unavailable(why) => assert!(why.contains("retry after 120 s"), "{why}"),
            _ => panic!("expected unavailable"),
        }
    }

    #[tokio::test]
    async fn short_retry_after_is_waited_and_retried() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(429).insert_header("retry-after", "1"))
            .up_to_n_times(1)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok": true})))
            .mount(&server)
            .await;
        let http = reqwest::Client::new();
        let url = format!("{}/x", server.uri());
        assert!(matches!(fetch_json(&http, &url).await, Fetched::Json(_)));
    }

    #[test]
    fn match_types() {
        let m =
            sourcify_match_type(&json!({"match": "exact_match", "runtimeMatch": "exact_match"}));
        assert_eq!(m.match_type, "exact");
        assert_eq!(
            sourcify_match_type(&json!({"match": "match"})).match_type,
            "partial"
        );
        assert_eq!(sourcify_match_type(&json!({})).match_type, "not_verified");
        let b = blockscout_match_type(
            &json!({"is_verified": true, "is_fully_verified": false, "is_partially_verified": true}),
        );
        assert_eq!(b.match_type, "partial");
        assert_eq!(
            blockscout_match_type(&json!({"creation_bytecode": "0x"})).match_type,
            "unknown"
        );
    }

    const ABI: &str = r#"[{"type":"function","name":"owner","inputs":[],"outputs":[{"name":"","type":"address"}],"stateMutability":"view"}]"#;

    #[test]
    fn sourcify_response_becomes_metadata() {
        let value = json!({
            "match": "exact_match",
            "abi": serde_json::from_str::<serde_json::Value>(ABI).unwrap(),
            "sources": {"contracts/A.sol": {"content": "contract A {}"}},
            "compilation": {"name": "A", "compilerVersion": "0.8.20+commit.a1b79de6",
                "compilerSettings": {"optimizer": {"enabled": true, "runs": 200}, "evmVersion": "paris"}}
        });
        let found = parse_sourcify(&value).unwrap();
        assert_eq!(found.origin.to_string(), "Sourcify (exact_match)");
        assert_eq!(found.abi.functions().count(), 1);
        let metadata = found.to_metadata();
        assert_eq!(metadata.contract_name, "A");
        assert_eq!(metadata.optimization_used, 1);
        assert_eq!(metadata.runs, 200);
        assert_eq!(
            metadata.source_code.sources()["contracts/A.sol"].content,
            "contract A {}"
        );

        assert!(parse_sourcify(&json!({"match": null, "chainId": "1"})).is_none());
    }

    #[test]
    fn blockscout_response_needs_verification_and_keeps_all_files() {
        let value = json!({
            "is_verified": true, "name": "B", "file_path": "src/B.sol", "source_code": "contract B {}",
            "additional_sources": [{"file_path": "src/Lib.sol", "source_code": "library L {}"}],
            "abi": serde_json::from_str::<serde_json::Value>(ABI).unwrap(),
            "compiler_version": "v0.8.19", "optimization_enabled": false, "evm_version": "default"
        });
        let found = parse_blockscout(&value, "eth.blockscout.com").unwrap();
        assert_eq!(found.sources.len(), 2);
        assert_eq!(
            found.origin.to_string(),
            "Blockscout (eth.blockscout.com, unknown match)"
        );
        assert!(parse_blockscout(&json!({"is_verified": false}), "h").is_none());
    }
}
