//! ethcli-mcp - MCP Server for ethcli
//!
//! Exposes core ethcli functionality as MCP tools for use with AI assistants.
//!
//! ## IMPORTANT: STDIO Protocol
//!
//! MCP uses STDIO for communication. All logging MUST go to stderr.
//! NEVER write non-MCP output to stdout.

// Prevent accidental stdout writes which would break MCP protocol
#![deny(clippy::print_stdout)]
#![deny(clippy::print_stderr)]
#![deny(clippy::dbg_macro)]

mod executor;
mod tools;
mod types;

use rmcp::{
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{CallToolResult, ContentBlock, Implementation, ServerCapabilities, ServerConfig},
    tool, tool_handler, tool_router,
    transport::stdio,
    ServerHandler, ServiceExt,
};
use tracing_subscriber::{fmt, prelude::*, EnvFilter};

// Re-export all types for use in tool implementations
use tools::ToResponse;
use types::*;

// =============================================================================
// MCP SERVER
// =============================================================================

/// Main MCP server handler
#[derive(Clone)]
pub struct EthcliMcpServer {
    tool_router: ToolRouter<Self>,
    /// Tools that take the `fields` input
    fields_tools: std::sync::Arc<std::collections::HashSet<String>>,
}

/// Environment variable that limits which tools the server offers
const TOOLSETS_ENV: &str = "ETHCLI_MCP_TOOLSETS";

/// The tools in the `core` toolset: the ones that answer most questions in
/// one call. Names not in this build are ignored.
const CORE_TOOLS: &[&str] = &[
    "contract_inspect",
    "contract_call",
    "contract_abi",
    "contract_source",
    "tx_analyze",
    "rpc_multicall",
    "rpc_call",
    "rpc_balance",
    "rpc_block_at",
    "rpc_find_change",
    "rpc_code_summary",
    "logs",
    "token_info",
    "account_txs",
    "account_funded_by",
    "sig_lookup",
    "sig_error",
    "safe_info",
    "safe_queue",
    "safe_tx",
    "simulate_call",
    "simulate_tx",
    "price",
    "quote_best",
    "gas_oracle",
];

/// Which tools to offer for a `ETHCLI_MCP_TOOLSETS` value.
///
/// Unset, empty or `all` keeps every tool. Otherwise the value is a
/// comma-separated list of entries, each one of:
/// - `core`: the tools in [`CORE_TOOLS`];
/// - a group, the part of a tool name before its first `_` (`curve`,
///   `tenderly`, `account`, ...), which keeps every tool in that group;
/// - a full tool name.
///
/// Returns the tools to keep and the entries that matched nothing.
fn select_tools(all: &[String], spec: Option<&str>) -> (Vec<String>, Vec<String>) {
    let entries: Vec<&str> = spec
        .unwrap_or("")
        .split(',')
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
        .collect();
    if entries.is_empty() || entries.iter().any(|e| e.eq_ignore_ascii_case("all")) {
        return (all.to_vec(), Vec::new());
    }
    let matches = |entry: &str, tool: &str| {
        let entry = entry.to_ascii_lowercase();
        (entry == "core" && CORE_TOOLS.contains(&tool))
            || tool == entry
            || tool.split('_').next() == Some(entry.as_str())
    };
    let keep = all
        .iter()
        .filter(|tool| entries.iter().any(|e| matches(e, tool)))
        .cloned()
        .collect();
    let unknown = entries
        .iter()
        .filter(|e| !all.iter().any(|tool| matches(e, tool)))
        .map(|e| e.to_string())
        .collect();
    (keep, unknown)
}

impl EthcliMcpServer {
    pub fn new() -> Self {
        let mut tool_router = Self::tool_router();
        let spec = std::env::var(TOOLSETS_ENV).ok();
        let all: Vec<String> = tool_router
            .list_all()
            .into_iter()
            .map(|tool| tool.name.to_string())
            .collect();
        let (keep, unknown) = select_tools(&all, spec.as_deref());
        if !unknown.is_empty() {
            tracing::warn!(
                entries = ?unknown,
                "{TOOLSETS_ENV} entries that match no tool were ignored"
            );
        }
        if keep.len() < all.len() {
            for name in all.iter().filter(|name| !keep.contains(name)) {
                tool_router.remove_route(name);
            }
            tracing::info!(
                offered = keep.len(),
                of = all.len(),
                "tools limited by {TOOLSETS_ENV}"
            );
        }
        let fields_tools = std::sync::Arc::new(add_fields_parameter(&mut tool_router));
        Self {
            tool_router,
            fields_tools,
        }
    }
}

/// Name of the input every tool accepts for trimming its JSON result.
const FIELDS_PARAM: &str = "fields";

/// Can `fields` be offered on this tool? Only read-only tools (a write must
/// never run and then report a `fields` failure), and not `health`, whose
/// probe runs `ethcli --version`. A read tool whose result is text fails
/// with `invalid_argument`, which is harmless since nothing changed.
fn accepts_fields(tool: &rmcp::model::Tool) -> bool {
    let read_only = tool
        .annotations
        .as_ref()
        .and_then(|a| a.read_only_hint)
        .unwrap_or(false);
    read_only && tool.name != "health"
}

/// Add the optional `fields` input to the published schema of every tool that
/// can take it (see [`accepts_fields`]), in one place rather than in each
/// input struct. `call_tool` takes it out of the arguments before they reach
/// the tool, so strict input structs (`deny_unknown_fields`) never see it.
/// Returns the names of those tools.
fn add_fields_parameter(
    router: &mut ToolRouter<EthcliMcpServer>,
) -> std::collections::HashSet<String> {
    let mut names = std::collections::HashSet::new();
    for route in router.map.values_mut() {
        if !accepts_fields(&route.attr) {
            continue;
        }
        names.insert(route.attr.name.to_string());
        let mut schema = (*route.attr.input_schema).clone();
        let properties = schema
            .entry("properties")
            .or_insert_with(|| serde_json::Value::Object(Default::default()));
        if let Some(properties) = properties.as_object_mut() {
            properties.entry(FIELDS_PARAM).or_insert_with(|| {
                serde_json::json!({
                    "type": "string",
                    "description": "Return only these fields of the JSON result: comma-separated, \
                        dot paths into nested objects (e.g. \"hash,value\" or \"balance.wei\"), \
                        applied to each element of an array. Fails if the result is not JSON."
                })
            });
        }
        route.attr.input_schema = std::sync::Arc::new(schema);
    }
    names
}

/// Take the `fields` input out of a tool call's arguments.
fn take_fields_argument(
    arguments: Option<&mut rmcp::model::JsonObject>,
) -> Result<Option<String>, rmcp::ErrorData> {
    match arguments.and_then(|args| args.remove(FIELDS_PARAM)) {
        None | Some(serde_json::Value::Null) => Ok(None),
        Some(serde_json::Value::String(s)) if s.trim().is_empty() => Ok(None),
        Some(serde_json::Value::String(s)) if s.len() <= 1024 && !s.contains('\0') => Ok(Some(s)),
        Some(_) => Err(rmcp::ErrorData::invalid_params(
            "`fields` must be a comma-separated string of field paths (at most 1024 bytes)",
            None,
        )),
    }
}

impl Default for EthcliMcpServer {
    fn default() -> Self {
        Self::new()
    }
}

// Tool implementations using the tool_router macro
#[tool_router(router = tool_router)]
impl EthcliMcpServer {
    // =========================================================================
    // LOGS
    // =========================================================================

    #[tool(
        description = "Query event logs from a contract with optional filters",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn logs(&self, Parameters(input): Parameters<LogsInput>) -> CallToolResult {
        tools::logs(
            &input.contract,
            input.event.as_deref(),
            input.from_block.as_deref(),
            input.to_block.as_deref(),
            Some(&input.chain),
        )
        .await
        .to_response()
    }

    // =========================================================================
    // TRANSACTION
    // =========================================================================

    #[tool(
        description = "Analyze an Ethereum transaction in one call: decoded events, token transfers, the method call, the fee, the position in the block, and the net balance change per address and token (balance_changes). Native-token entries marked partial are incomplete: transfers made inside the call are not seen without a trace. With full=true it traces the call so those are exact, and also returns the block time and, for a failed transaction, the decoded revert reason, so rpc_receipt and rpc_block are not needed afterwards. graph=true returns a Mermaid flowchart of who paid whom instead. Supports partial tx hashes when block number is provided.",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn tx_analyze(&self, Parameters(input): Parameters<TxAnalyzeInput>) -> CallToolResult {
        tools::tx_analyze(
            &input.hash,
            Some(&input.chain),
            input.block,
            input.full,
            input.graph,
        )
        .await
        .to_response()
    }

    // =========================================================================
    // ACCOUNT
    // =========================================================================

    #[tool(
        description = "Get comprehensive account information including balance and transaction count",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn account_info(
        &self,
        Parameters(input): Parameters<AccountAddressInput>,
    ) -> CallToolResult {
        tools::account_info(&input.address, Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "Get the native token (ETH) balance for one or more addresses",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn account_balance(
        &self,
        Parameters(input): Parameters<AccountBalanceInput>,
    ) -> CallToolResult {
        let mut addresses = input.addresses;
        if addresses.is_empty() {
            if let Some(address) = input.address {
                addresses.push(address);
            }
        }

        tools::account_balance(&addresses, Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "List transactions for an address with pagination and inclusive block bounds. Set all=true to read the whole history in one call (1,000 rows per request, walking past the explorer's 10,000-row window; max_pages caps the requests). Tool output over 1 MB is cut off, which is roughly 2,000 transactions, so keep max_pages small here or use the CLI with -o ndjson for full histories.",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn account_txs(&self, Parameters(input): Parameters<AccountTxsInput>) -> CallToolResult {
        tools::account_txs(
            &input.address,
            Some(&input.chain),
            input.page,
            input.limit,
            input.sort.as_deref(),
            input.start_block,
            input.end_block,
            input.all,
            input.max_pages,
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get internal transactions for an address with pagination; all=true reads the whole history",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn account_internal_txs(
        &self,
        Parameters(input): Parameters<AccountInternalTxsInput>,
    ) -> CallToolResult {
        tools::account_internal_txs(
            &input.address,
            Some(&input.chain),
            input.page,
            input.limit,
            input.all,
            input.max_pages,
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Who first funded an address: funder, amount, block, time and transaction. Uses the explorer's paid funded-by endpoint when the key's plan allows; otherwise the earliest incoming native-token transfer (source: first_incoming_transfer, token transfers not considered)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn account_funded_by(
        &self,
        Parameters(input): Parameters<ContractAddressInput>,
    ) -> CallToolResult {
        tools::account_funded_by(&input.address, Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "Open token approvals of an address with the amount at risk: pairs found from its Approval, ApprovalForAll and Permit2 events (explorer logs), current allowance, balance and Permit2 allowance/expiry read on chain, zero allowances dropped, sorted by exposure = min(allowance, balance) with USD where priced. Flags unlimited, expired, EOA and unverified spenders; reports an EIP-7702 delegation. Check `complete` and `scan` for truncation",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn account_approvals(
        &self,
        Parameters(input): Parameters<AccountApprovalsInput>,
    ) -> CallToolResult {
        tools::account_approvals(
            &input.address,
            Some(&input.chain),
            input.from_block,
            input.max_pages,
            input.no_price,
            input.include_zero_exposure,
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Names and labels for up to 100 addresses: explorer name tags and labels (needs an Etherscan Pro Plus plan; otherwise a note says so), the local address book, and ethcli's built-in labels",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn account_labels(
        &self,
        Parameters(input): Parameters<AccountLabelsInput>,
    ) -> CallToolResult {
        tools::account_labels(&input.addresses, Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "Get ERC20 token transfers for an address with optional token filter and pagination; all=true reads the whole history",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn account_erc20(
        &self,
        Parameters(input): Parameters<AccountErc20Input>,
    ) -> CallToolResult {
        tools::account_erc20(
            &input.address,
            Some(&input.chain),
            input.token.as_deref(),
            input.page,
            input.limit,
            input.all,
            input.max_pages,
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get ERC721 NFT transfers for an address with optional token filter and pagination",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn account_erc721(
        &self,
        Parameters(input): Parameters<AccountErc721Input>,
    ) -> CallToolResult {
        tools::account_erc721(
            &input.address,
            Some(&input.chain),
            input.token.as_deref(),
            input.page,
            input.limit,
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get ERC1155 token transfers for an address with optional token filter and pagination",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn account_erc1155(
        &self,
        Parameters(input): Parameters<AccountErc1155Input>,
    ) -> CallToolResult {
        tools::account_erc1155(
            &input.address,
            Some(&input.chain),
            input.token.as_deref(),
            input.page,
            input.limit,
        )
        .await
        .to_response()
    }

    // =========================================================================
    // CONTRACT
    // =========================================================================

    #[tool(
        description = "Fetch the ABI for a verified contract from Etherscan",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn contract_abi(
        &self,
        Parameters(input): Parameters<ContractAbiInput>,
    ) -> CallToolResult {
        tools::contract_abi(&input.address, Some(&input.chain), input.output.as_deref())
            .await
            .to_response()
    }

    #[tool(
        description = "Verified source code for a contract (Etherscan, else Sourcify, then Blockscout). The full source can be very large: use list=true to see the files, then function, grep or file to return only the part you need. json=true returns the files with each contract's compiler settings: evm_version, via_ir (null when no verifier reports it; via_ir_from says where it came from), optimizer enabled/runs and libraries",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn contract_source(
        &self,
        Parameters(input): Parameters<ContractSourceInput>,
    ) -> CallToolResult {
        tools::contract_source(
            &input.address,
            Some(&input.chain),
            input.output.as_deref(),
            input.list,
            input.file.as_deref(),
            input.function.as_deref(),
            input.grep.as_deref(),
            input.json,
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Everything about an address in one call: EOA, contract or EIP-7702 delegated EOA; proxy kind, implementation and admin (clones with immutable args, such as Sudoswap pairs, also give the appended args under proxy.immutable_args: hex plus a guessed split into words and address-looking chunks, raw data); verified name and creator; token name, symbol, decimals and supply; Safe owners and threshold; owner; ERC-4626 asset; and the function list (from the verified ABI of the code that runs, or recovered from bytecode with guessed names when unverified). Use this first for an unknown address instead of chaining rpc_code, contract_selectors, contract_abi, contract_creation and token_info. Parts that could not be fetched are listed under notes",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn contract_inspect(
        &self,
        Parameters(input): Parameters<ContractAddressInput>,
    ) -> CallToolResult {
        tools::contract_inspect(&input.address, Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "Get contract creation transaction and creator address",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn contract_creation(
        &self,
        Parameters(input): Parameters<ContractAddressInput>,
    ) -> CallToolResult {
        tools::contract_creation(&input.address, Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "Extract function selectors from bytecode using evmole. Returns selectors, arguments, and state mutability without requiring ABI or source code.",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn contract_selectors(
        &self,
        Parameters(input): Parameters<ContractSelectorsInput>,
    ) -> CallToolResult {
        tools::contract_selectors(
            &input.address,
            Some(&input.chain),
            input.lookup,
            input.follow_proxy,
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Decompile an unverified contract with optional external decompilers: evmdec (default) or heimdall, or backend all for every installed one (if none is installed, returns install steps, ethcli's own facts and a Dedaub link). ethcli fetches the code itself (following real proxies, including clones with immutable args) and runs each offline with no environment, no config and a timeout. Each result is under decompilers[]. Read cross_check first: warnings where the decompiled text misses sensitive opcodes (tx.origin, delegatecall, selfdestruct, storage writes), evmole vs evmdec type disagreements, and 'not found by evmdec' items, which are not facts. Everything under heuristic is a guess, not source",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn contract_decompile(
        &self,
        Parameters(input): Parameters<ContractDecompileInput>,
    ) -> CallToolResult {
        tools::contract_decompile(
            &input.address,
            Some(&input.chain),
            input.block.as_deref(),
            input.no_follow_proxy,
            input.follow_proxy,
            input.follow_proxy_target.as_deref(),
            input.timeout,
            input.backend.as_deref(),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Compiler fingerprint of deployed code: compiler and version and metadata hash type from the CBOR metadata, embedded metadata of created contracts, minimum EVM version from executed opcodes (PUSH0, MCOPY, TLOAD) and max_evm_version (paris when solc >= 0.8.20 code has no PUSH0; push0_executed / push0_in_code, evm_version_reasons), a legacy vs via-IR guess, an optimizer runs hint (optimizer_runs_hint from how constants are written, with evidence pcs, and a bound or unknown when the evidence is weak; optimizer=likely off when two shapes the optimizer removes are both frequent, and the runs hint is then unknown; these are heuristic hints, starting points for a build; output_tiers says which fields are facts, bounds and hints), dispatcher (no selector dispatcher: fallback-only / packed-calldata executor) when there are no selectors but calldata is read, and an upper bound on address-shaped immutables. Proxies are followed to the implementation (target.resolved_via) only when the call analysis confirms the code delegates every unmatched call through the slot; a slot value that is set but not confirmed (for example a contract with its own dispatcher that keeps a library in the EIP-1967 slot) is reported in target.proxy_slot and not followed unless follow_proxy=true; a proxy whose target depends on msg.sender (an admin gets one implementation, everyone else another, as in Arbitrum's RollupProxy) is never followed by default: proxy_slot.candidates lists each slot, value and caller (admin/user), and follow_proxy follows the user one or follow_proxy_target picks; for a clone with immutable args (wighawag, Sudoswap pairs, Solady LibClone) target.immutable_args holds the appended data (raw; the word/address split is a guess). First step before rebuilding source for an unverified contract",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn contract_fingerprint(
        &self,
        Parameters(input): Parameters<ContractFingerprintInput>,
    ) -> CallToolResult {
        tools::contract_fingerprint(
            &input.address,
            Some(&input.chain),
            input.block.as_deref(),
            input.no_follow_proxy,
            input.follow_proxy,
            input.follow_proxy_target.as_deref(),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Compare a local compiled artifact (forge out/<File>.sol/<Name>.json, ideally built with --ast, or solc standard-JSON output) with deployed code. Masks immutables and library addresses (reports their values), compares metadata separately. Verdict exact, partial (equal ignoring metadata: NOT verified, never report it as verified), partial_unverified_metadata (as partial, but the deployed metadata bytes could hide reachable code: never report it as a clean partial) or mismatch with the first differing offset, the function it falls in and a per-function different/equal_shifted/equal table (equal_shifted: sizes differ but the function's instructions match once jump offsets are ignored; only_different=true keeps only different rows); diff=true adds aligned artifact vs deployed opcodes (equal/changed/inserted/deleted) for each different function. Optional creation_tx compares creation code and returns constructor arguments",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn contract_match(
        &self,
        Parameters(input): Parameters<ContractMatchInput>,
    ) -> CallToolResult {
        tools::contract_match(
            &input.address,
            &input.artifact,
            input.contract.as_deref(),
            input.creation_tx.as_deref(),
            input.build_info.as_deref(),
            Some(&input.chain),
            input.block.as_deref(),
            input.no_follow_proxy,
            input.follow_proxy,
            input.follow_proxy_target.as_deref(),
            input.diff,
            input.only_different,
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Disassemble contract bytecode into EVM opcodes. Shows offset, opcode name, and operands.",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn contract_disassemble(
        &self,
        Parameters(input): Parameters<ContractDisassembleInput>,
    ) -> CallToolResult {
        tools::contract_disassemble(&input.address, Some(&input.chain), input.limit)
            .await
            .to_response()
    }

    #[tool(
        description = "Get opcode frequency statistics for contract bytecode. Shows category totals and top opcodes by frequency.",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn contract_opcodes(
        &self,
        Parameters(input): Parameters<ContractOpcodesInput>,
    ) -> CallToolResult {
        tools::contract_opcodes(&input.address, Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "Comprehensive bytecode security analysis. Detects dangerous opcodes, extracts selectors, follows proxies, and can include dispatcher mapping plus handler guard/check heuristics. Use follow_proxy with dispatcher/checks for unverified contract review.",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn contract_analyze(
        &self,
        Parameters(input): Parameters<ContractAnalyzeInput>,
    ) -> CallToolResult {
        tools::contract_analyze(tools::ContractAnalyzeArgs {
            address: &input.address,
            chain: Some(&input.chain),
            include_disassembly: input.include_disassembly,
            limit: input.limit,
            lookup: input.lookup,
            follow_proxy: input.follow_proxy,
            dispatcher: input.dispatcher,
            checks: input.checks,
            no_inference: input.no_inference,
        })
        .await
        .to_response()
    }

    #[tool(
        description = "Call sites and access control recovered from bytecode (inferred, works on unverified contracts). For every CALL/DELEGATECALL/STATICCALL/CALLCODE/CREATE/CREATE2: pc, containing function, and where the target, outgoing selector, value and arguments come from (constant, storage slot, calldata offset, msg_sender, call_return, keccak, unresolved). Per function: ORIGIN/CALLER pcs, guards (msg.sender/tx.origin/address(this) compared with a constant, slot or mapping), DELEGATECALL, SELFDESTRUCT, CREATE, SSTORE. Always check `coverage`: unresolved means unknown, not safe. Prefer these facts over decompiler text for access control and call targets.",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn contract_calls(
        &self,
        Parameters(input): Parameters<ContractCallsInput>,
    ) -> CallToolResult {
        tools::contract_calls(tools::ContractCallsArgs {
            address: &input.address,
            chain: Some(&input.chain),
            block: input.block.as_deref(),
            follow_proxy: input.follow_proxy,
            lookup: input.lookup,
            max_steps: input.max_steps,
            timeout: input.timeout,
        })
        .await
        .to_response()
    }

    #[tool(
        description = "Verified contracts with the same or similar runtime code (Etherscan similar match, Blockscout verified twin), each checked by comparing code hashes, plus how the address itself is verified on Sourcify and Blockscout (exact or partial match). Read-only.",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn contract_twins(
        &self,
        Parameters(input): Parameters<ContractTwinsInput>,
    ) -> CallToolResult {
        tools::contract_twins(&input.address, Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "Ask Sourcify to verify an unverified contract against similar verified code. This publishes a verified match on Sourcify when it succeeds. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn contract_twins_submit_similarity(
        &self,
        Parameters(input): Parameters<ContractTwinsInput>,
    ) -> CallToolResult {
        tools::contract_twins_submit_similarity(&input.address, Some(&input.chain))
            .await
            .to_response()
    }

    // =========================================================================
    // TOKEN
    // =========================================================================

    #[tool(
        description = "Get token metadata (name, symbol, decimals, total supply)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn token_info(&self, Parameters(input): Parameters<TokenInfoInput>) -> CallToolResult {
        tools::token_info(&input.address, Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "Get top token holders",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn token_holders(
        &self,
        Parameters(input): Parameters<TokenHoldersInput>,
    ) -> CallToolResult {
        tools::token_holders(&input.address, Some(&input.chain), input.limit)
            .await
            .to_response()
    }

    #[tool(
        description = "Get token balance for one or more tokens and holders, with optional tag filtering",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn token_balance(
        &self,
        Parameters(input): Parameters<TokenBalanceInput>,
    ) -> CallToolResult {
        let mut tokens = input.tokens;
        if tokens.is_empty() {
            if let Some(token) = input.token {
                tokens.push(token);
            }
        }

        let mut holders = input.holders;
        if holders.is_empty() {
            if let Some(address) = input.address {
                holders.push(address);
            }
        }

        tools::token_balance(
            &tokens,
            &holders,
            input.tag.as_deref(),
            input.show_zero,
            Some(&input.chain),
        )
        .await
        .to_response()
    }

    // =========================================================================
    // GAS
    // =========================================================================

    #[tool(
        description = "Get current gas prices from multiple sources",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gas_oracle(&self, Parameters(input): Parameters<GasOracleInput>) -> CallToolResult {
        tools::gas_oracle(Some(&input.chain)).await.to_response()
    }

    #[tool(
        description = "Estimate confirmation time for a given gas price in gwei",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gas_estimate(
        &self,
        Parameters(input): Parameters<GasEstimateInput>,
    ) -> CallToolResult {
        tools::gas_estimate(input.gwei, Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "Estimate the full cost of a transaction: L2 execution fee plus the L1 data fee on rollups (OP-stack via GasPriceOracle, Arbitrum via NodeInterface), in native token and USD. On L1 chains the L1 fee is null (not applicable)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gas_cost(&self, Parameters(input): Parameters<GasCostInput>) -> CallToolResult {
        tools::gas_cost(&input).await.to_response()
    }

    // =========================================================================
    // SIGNATURE LOOKUP
    // =========================================================================

    #[tool(
        description = "Lookup function signature from 4-byte selector",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn sig_fn(&self, Parameters(input): Parameters<SigLookupInput>) -> CallToolResult {
        tools::sig_fn(&input.selector).await.to_response()
    }

    #[tool(
        description = "Hash a function, event or error signature locally (no network) to its canonical form, 4-byte selector and 32-byte topic. Accepts parameter names and the \"name(args)(returns)\" form (the return part is not hashed)",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn sig_hash(&self, Parameters(input): Parameters<SigHashInput>) -> CallToolResult {
        tools::sig_hash(&input.signature).await.to_response()
    }

    #[tool(
        description = "Lookup a signature from a 4-byte function selector or a 32-byte event topic; the kind is picked from the length",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn sig_lookup(&self, Parameters(input): Parameters<SigLookupInput>) -> CallToolResult {
        tools::sig_lookup(&input.selector).await.to_response()
    }

    #[tool(
        description = "Decode revert data into its error name and arguments: Error(string), Panic(uint256) with its meaning, or a custom error looked up by selector. Reverted contract_call, rpc_call and rpc_multicall results already include this",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn sig_error(&self, Parameters(input): Parameters<SigErrorInput>) -> CallToolResult {
        tools::sig_error(&input.data).await.to_response()
    }

    #[tool(
        description = "Safe (Gnosis Safe) multisig state read on chain in one request: owners, threshold, nonce, version, modules, guard, fallback handler and singleton. Works on any chain, no API needed",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn safe_info(&self, Parameters(input): Parameters<SafeAddressInput>) -> CallToolResult {
        tools::safe_info(&input.safe, Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "Pending Safe transactions from the Safe Transaction Service with nonce at or above the on-chain nonce: decoded method, confirmations against the on-chain threshold, which owners signed and which have not, and whether several proposals share a nonce. Read-only",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn safe_queue(&self, Parameters(input): Parameters<SafeListInput>) -> CallToolResult {
        tools::safe_queue(&input.safe, Some(&input.chain), input.limit)
            .await
            .to_response()
    }

    #[tool(
        description = "One Safe transaction by safeTxHash: calldata decoded (verified ABI, else signature database marked as a guess), MultiSend batches unpacked into each inner call and decoded, confirmations, and for a pending one the owners who have not signed",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn safe_tx(&self, Parameters(input): Parameters<SafeTxInput>) -> CallToolResult {
        tools::safe_tx(&input.safe_tx_hash, Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "Executed Safe transactions, newest first, with decoded method, success, execution time and chain transaction hash; page with limit and offset",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn safe_history(&self, Parameters(input): Parameters<SafeListInput>) -> CallToolResult {
        tools::safe_history(&input.safe, Some(&input.chain), input.limit, input.offset)
            .await
            .to_response()
    }

    #[tool(
        description = "Lookup event signature from topic hash",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn sig_event(&self, Parameters(input): Parameters<SigLookupInput>) -> CallToolResult {
        tools::sig_event(&input.selector).await.to_response()
    }

    // =========================================================================
    // CAST (Conversions)
    // =========================================================================

    #[tool(
        description = "Convert amount to wei",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn cast_to_wei(&self, Parameters(input): Parameters<CastToWeiInput>) -> CallToolResult {
        tools::cast_to_wei(&input.amount, Some(&input.unit))
            .await
            .to_response()
    }

    #[tool(
        description = "Convert wei to ether or gwei",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn cast_from_wei(
        &self,
        Parameters(input): Parameters<CastFromWeiInput>,
    ) -> CallToolResult {
        tools::cast_from_wei(&input.wei, Some(&input.unit))
            .await
            .to_response()
    }

    #[tool(
        description = "Convert decimal to hex",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn cast_to_hex(&self, Parameters(input): Parameters<CastValueInput>) -> CallToolResult {
        tools::cast_to_hex(&input.value).await.to_response()
    }

    #[tool(
        description = "Convert hex to decimal",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn cast_to_dec(&self, Parameters(input): Parameters<CastValueInput>) -> CallToolResult {
        tools::cast_to_dec(&input.value).await.to_response()
    }

    #[tool(
        description = "Compute keccak256 hash",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn cast_keccak(&self, Parameters(input): Parameters<CastValueInput>) -> CallToolResult {
        tools::cast_keccak(&input.value).await.to_response()
    }

    #[tool(
        description = "Compute the storage slot of a mapping entry: keccak256(abi.encode(key, slot))",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn cast_index(&self, Parameters(input): Parameters<CastIndexInput>) -> CallToolResult {
        tools::cast_index(&input.key_type, &input.key, &input.slot)
            .await
            .to_response()
    }

    #[tool(
        description = "Get 4-byte function selector from signature",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn cast_sig(&self, Parameters(input): Parameters<CastSigInput>) -> CallToolResult {
        tools::cast_sig(&input.signature).await.to_response()
    }

    #[tool(
        description = "Get event topic from signature",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn cast_topic(&self, Parameters(input): Parameters<CastSigInput>) -> CallToolResult {
        tools::cast_topic(&input.signature).await.to_response()
    }

    #[tool(
        description = "Checksum an Ethereum address (EIP-55)",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn cast_checksum(&self, Parameters(input): Parameters<CastValueInput>) -> CallToolResult {
        tools::cast_checksum(&input.value).await.to_response()
    }

    #[tool(
        description = "ABI encode function arguments",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn cast_abi_encode(
        &self,
        Parameters(input): Parameters<CastAbiEncodeInput>,
    ) -> CallToolResult {
        tools::cast_abi_encode(&input.sig, input.args)
            .await
            .to_response()
    }

    #[tool(
        description = "ABI decode calldata with selector or raw ABI-encoded payload",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn cast_abi_decode(
        &self,
        Parameters(input): Parameters<CastAbiDecodeInput>,
    ) -> CallToolResult {
        tools::cast_abi_decode(&input.sig, &input.data)
            .await
            .to_response()
    }

    // =========================================================================
    // RPC
    // =========================================================================

    #[tool(
        description = "Make an eth_call to a contract (read-only). Give hex calldata (data), or a signature (sig) with args; sig in the form \"name(types)(return types)\" also decodes the result",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn rpc_call(&self, Parameters(input): Parameters<RpcCallInput>) -> CallToolResult {
        tools::rpc_call(
            &input.to,
            input.data.as_deref(),
            input.sig.as_deref(),
            input.args.as_deref(),
            Some(&input.chain),
            input.block.as_deref(),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get block information with optional full transactions",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn rpc_block(&self, Parameters(input): Parameters<RpcBlockInput>) -> CallToolResult {
        tools::rpc_block(
            &input.block,
            Some(&input.chain),
            input.full,
            input.rpc_url.as_deref(),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Read the 32-byte word at a storage slot (all 64 hex digits, leading zeros kept; low_160_as_address gives the low 20 bytes as an address when the upper 12 bytes are zero (it may still be a number))",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn rpc_storage(&self, Parameters(input): Parameters<RpcStorageInput>) -> CallToolResult {
        tools::rpc_storage(&input.address, &input.slot, Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "Get contract bytecode",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn rpc_code(&self, Parameters(input): Parameters<RpcAddressInput>) -> CallToolResult {
        tools::rpc_code(&input.address, Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "Get account nonce (transaction count)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn rpc_nonce(&self, Parameters(input): Parameters<RpcAddressInput>) -> CallToolResult {
        tools::rpc_nonce(&input.address, Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "Get transaction receipt",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn rpc_receipt(&self, Parameters(input): Parameters<RpcHashInput>) -> CallToolResult {
        tools::rpc_receipt(&input.hash, Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "Size and code hash of an address without returning the bytecode: whether it has code, how many bytes, and the EIP-7702 delegate if it is a delegated EOA. Use this instead of rpc_code to test whether an address is a contract or whether its code changed",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn rpc_code_summary(
        &self,
        Parameters(input): Parameters<RpcAddressInput>,
    ) -> CallToolResult {
        tools::rpc_code_summary(&input.address, Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "Run many read-only contract calls at one block in a single request (Multicall3), decoded, in input order. Use this instead of repeating contract_call or rpc_call. With several blocks or a block range the same calls are repeated at each block, which gives a time series. msg.sender is the Multicall3 contract",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn rpc_multicall(
        &self,
        Parameters(input): Parameters<RpcMulticallInput>,
    ) -> CallToolResult {
        let mut lines = String::new();
        for call in &input.calls {
            let parts = std::iter::once(&call.address)
                .chain(std::iter::once(&call.sig))
                .chain(call.args.iter());
            for (i, part) in parts.enumerate() {
                if part.is_empty() || part.chars().any(|c| c.is_whitespace() || c == '#') {
                    return Err::<String, tools::ToolError>(tools::ToolError::InvalidInput(
                        format!(
                            "address, sig and args must be non-empty and contain no whitespace or '#': {part:?}"
                        ),
                    ))
                    .to_response();
                }
                if i > 0 {
                    lines.push(' ');
                }
                lines.push_str(part);
            }
            lines.push('\n');
        }
        tools::rpc_multicall(
            &lines,
            input.block.as_deref(),
            input.block_range.as_deref(),
            Some(&input.chain),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Find the block for a time: the latest block at or before a date, Unix timestamp (@1706700000) or age (7d). Exact, by binary search over block headers. The same time forms are also accepted directly as the `block` of rpc_balance, rpc_multicall and contract_call",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn rpc_block_at(&self, Parameters(input): Parameters<RpcBlockAtInput>) -> CallToolResult {
        tools::rpc_block_at(&input.time, Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "Find the block where a value changed, by binary search over blocks (about log2(range) reads; needs an archive endpoint for old blocks). target: call (value = \"<address> <signature> [args...]\" with return types, e.g. balanceOf(address)(uint256)), balance, storage (with slot), code (deployment) or nonce. Returns the first block in (from, to] where the value differs from its value at `from`, with time, old and new values, top-level transactions to or from the address, and rpc_calls. Assumes one change: without all it finds a boundary, not necessarily the first change (single_change_assumed=true, note). When the first change matters set all=true and read changes[0]; a warning field means the value changed several times",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn rpc_find_change(
        &self,
        Parameters(input): Parameters<RpcFindChangeInput>,
    ) -> CallToolResult {
        tools::rpc_find_change(
            &input.target,
            &input.value,
            input.slot.as_deref(),
            &input.from,
            input.to.as_deref(),
            input.all,
            Some(&input.chain),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get a transaction by hash (eth_getTransactionByHash): sender, recipient, value, nonce, gas and input as the node returns them",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn rpc_tx(&self, Parameters(input): Parameters<RpcHashInput>) -> CallToolResult {
        tools::rpc_tx(&input.hash, Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "Get the native token balance of an address at a block, in wei and in ether",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn rpc_balance(&self, Parameters(input): Parameters<RpcBalanceInput>) -> CallToolResult {
        tools::rpc_balance(&input.address, input.block.as_deref(), Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "Get latest block number",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn rpc_block_number(
        &self,
        Parameters(input): Parameters<RpcChainInput>,
    ) -> CallToolResult {
        tools::rpc_block_number(Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "Get chain ID",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn rpc_chain_id(&self, Parameters(input): Parameters<RpcChainInput>) -> CallToolResult {
        tools::rpc_chain_id(Some(&input.chain)).await.to_response()
    }

    #[tool(
        description = "Get current gas price",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn rpc_gas_price(&self, Parameters(input): Parameters<RpcChainInput>) -> CallToolResult {
        tools::rpc_gas_price(Some(&input.chain)).await.to_response()
    }

    // =========================================================================
    // ENS
    // =========================================================================

    #[tool(
        description = "Resolve ENS name to Ethereum address",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn ens_resolve(&self, Parameters(input): Parameters<EnsResolveInput>) -> CallToolResult {
        tools::ens_resolve(&input.name).await.to_response()
    }

    #[tool(
        description = "Reverse lookup address to ENS name",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn ens_lookup(&self, Parameters(input): Parameters<EnsLookupInput>) -> CallToolResult {
        tools::ens_lookup(&input.address).await.to_response()
    }

    #[tool(
        description = "Compute ENS namehash for a domain",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn ens_namehash(
        &self,
        Parameters(input): Parameters<EnsNamehashInput>,
    ) -> CallToolResult {
        tools::ens_namehash(&input.name).await.to_response()
    }

    // =========================================================================
    // PRICE (Aggregated)
    // =========================================================================

    #[tool(
        description = "Get token price from multiple aggregated sources. With at (a date, time, age such as 7d, or block number) returns the historical price from DefiLlama with the time of the price point",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn price(&self, Parameters(input): Parameters<PriceInput>) -> CallToolResult {
        tools::price(&input.token, Some(&input.chain), input.at.as_deref())
            .await
            .to_response()
    }

    // =========================================================================
    // PORTFOLIO
    // =========================================================================

    #[tool(
        description = "Get aggregated portfolio/balances from multiple sources. Supports multiple addresses, tag filtering, aggregation, and min-value filtering.",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn portfolio(&self, Parameters(input): Parameters<PortfolioInput>) -> CallToolResult {
        tools::portfolio(
            &input.addresses,
            input.tag.as_deref(),
            input.aggregate,
            input.chain.as_deref(),
            input.source.as_deref(),
            input.min_value,
            input.show_sources,
            input.show_blacklisted,
        )
        .await
        .to_response()
    }

    // =========================================================================
    // NFTS
    // =========================================================================

    #[tool(
        description = "Get NFTs owned by an address",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn nfts(&self, Parameters(input): Parameters<NftsInput>) -> CallToolResult {
        tools::nfts(&input.address, Some(&input.chain))
            .await
            .to_response()
    }

    // =========================================================================
    // YIELDS
    // =========================================================================

    #[tool(
        description = "Get DeFi yield opportunities",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn yields(&self, Parameters(input): Parameters<YieldsInput>) -> CallToolResult {
        tools::yields(input.protocol.as_deref(), input.chain.as_deref())
            .await
            .to_response()
    }

    // =========================================================================
    // QUOTE (DEX Aggregated)
    // =========================================================================

    #[tool(
        description = "Get best swap quote across DEX aggregators. Supports human-readable amounts with decimals param. Prop AMM prices are conditional: they are returned in conditional_quotes and are never best_quote.",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn quote_best(&self, Parameters(input): Parameters<QuoteBestInput>) -> CallToolResult {
        tools::quote_best(
            &input.from_token,
            &input.to_token,
            &input.amount,
            Some(&input.chain),
            input.decimals,
            input.sender.as_deref(),
            input.slippage,
            input.show_tx,
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Compare quotes across DEX aggregators side-by-side. Quotes marked conditional (prop AMMs) are listed but not ranked; see conditional_quotes.",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn quote_compare(
        &self,
        Parameters(input): Parameters<QuoteCompareInput>,
    ) -> CallToolResult {
        tools::quote_compare(
            &input.from_token,
            &input.to_token,
            &input.amount,
            Some(&input.chain),
            input.decimals,
            input.sender.as_deref(),
            input.slippage,
            input.show_tx,
        )
        .await
        .to_response()
    }

    // =========================================================================
    // CHAINLINK
    // =========================================================================

    #[tool(
        description = "Get Chainlink oracle price",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn chainlink_price(
        &self,
        Parameters(input): Parameters<ChainlinkPriceInput>,
    ) -> CallToolResult {
        tools::chainlink_price(&input.token, Some(&input.chain), input.block.as_deref())
            .await
            .to_response()
    }

    #[tool(
        description = "Get Chainlink feed address for a token",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn chainlink_feed(
        &self,
        Parameters(input): Parameters<ChainlinkFeedInput>,
    ) -> CallToolResult {
        tools::chainlink_feed(&input.token, Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "List available Chainlink oracles",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn chainlink_oracles(
        &self,
        Parameters(input): Parameters<ChainlinkOraclesInput>,
    ) -> CallToolResult {
        tools::chainlink_oracles(Some(&input.chain))
            .await
            .to_response()
    }

    // =========================================================================
    // GOPLUS (Security)
    // =========================================================================

    #[tool(
        description = "Check token security info via GoPlus",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn goplus_token(&self, Parameters(input): Parameters<GoplusInput>) -> CallToolResult {
        tools::goplus_token(&input.address, input.chain_id)
            .await
            .to_response()
    }

    #[tool(
        description = "Check address security info via GoPlus",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn goplus_address(&self, Parameters(input): Parameters<GoplusInput>) -> CallToolResult {
        tools::goplus_address(&input.address, input.chain_id)
            .await
            .to_response()
    }

    #[tool(
        description = "Check NFT security info via GoPlus",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn goplus_nft(&self, Parameters(input): Parameters<GoplusInput>) -> CallToolResult {
        tools::goplus_nft(&input.address, input.chain_id)
            .await
            .to_response()
    }

    #[tool(
        description = "Check token approval security via GoPlus",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn goplus_approval(&self, Parameters(input): Parameters<GoplusInput>) -> CallToolResult {
        tools::goplus_approval(&input.address, input.chain_id)
            .await
            .to_response()
    }

    // =========================================================================
    // SOLODIT (Security Database)
    // =========================================================================

    #[tool(
        description = "Search security findings in Solodit database (filters: impact, firm, tag, protocol, protocol_category, forked, language, finder, reported, sort)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn solodit_search(
        &self,
        Parameters(input): Parameters<SoloditSearchInput>,
    ) -> CallToolResult {
        tools::solodit_search(&input).await.to_response()
    }

    #[tool(
        description = "Get a Solodit finding by slug, ID, or URL (best-effort: the API has no get-by-id endpoint, so this searches and matches exactly)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn solodit_get(&self, Parameters(input): Parameters<SoloditGetInput>) -> CallToolResult {
        tools::solodit_get(&input.slug).await.to_response()
    }

    // =========================================================================
    // UNISWAP
    // =========================================================================

    #[tool(
        description = "Get Uniswap pool information",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn uniswap_pool(
        &self,
        Parameters(input): Parameters<UniswapPoolInput>,
    ) -> CallToolResult {
        tools::uniswap_pool(&input.address, Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "Get ETH price from the Uniswap subgraph (Ethereum mainnet only)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn uniswap_eth_price(
        &self,
        Parameters(input): Parameters<UniswapEthPriceInput>,
    ) -> CallToolResult {
        tools::uniswap_eth_price(input.version.as_deref())
            .await
            .to_response()
    }

    #[tool(
        description = "Get top Uniswap pools by TVL from the subgraph (Ethereum mainnet only)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn uniswap_top_pools(
        &self,
        Parameters(input): Parameters<UniswapTopPoolsInput>,
    ) -> CallToolResult {
        tools::uniswap_top_pools(input.limit, input.version.as_deref())
            .await
            .to_response()
    }

    #[tool(
        description = "Get Uniswap LP positions for an address",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn uniswap_positions(
        &self,
        Parameters(input): Parameters<UniswapPositionsInput>,
    ) -> CallToolResult {
        tools::uniswap_positions(&input.address, Some(&input.chain), input.version.as_deref())
            .await
            .to_response()
    }

    #[tool(
        description = "Value one Uniswap LP position on-chain: a v3 or v4 NFT (token_id, version) or a v2-style pair (v2_pair + owner, also Sushi and other forks). Returns tokens, fee tier, tick range, in_range, token amounts, uncollected fees (v3 cross-checked with an eth_call of collect), USD values with the price source, and the method used",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn uniswap_position_value(
        &self,
        Parameters(input): Parameters<UniswapPositionValueInput>,
    ) -> CallToolResult {
        tools::uniswap_position_value(
            input.token_id.as_deref(),
            input.version.as_deref(),
            input.v2_pair.as_deref(),
            input.owner.as_deref(),
            Some(&input.chain),
            input.block,
            input.no_price.unwrap_or(false),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "List and value the open Uniswap v3 and v4 LP positions an address owns, on-chain (no subgraph). v3 ids are enumerated from the NonfungiblePositionManager; v4 ids are found from the v4 PositionManager's Transfer logs to the owner (from its deployment block, or from_block) and confirmed with ownerOf at the valuation block. The result's v4_discovery gives the source, block range, candidates and still-owned count; complete is false and total_value_usd null when any part could not be listed (reasons in incomplete). The v4 scan stops after max_scan_seconds (default 240)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn uniswap_lp_positions(
        &self,
        Parameters(input): Parameters<UniswapLpPositionsInput>,
    ) -> CallToolResult {
        tools::uniswap_lp_positions(&input).await.to_response()
    }

    // =========================================================================
    // CURVE
    // =========================================================================

    #[tool(
        description = "List Curve pools",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn curve_pools(&self, Parameters(input): Parameters<CurvePoolsInput>) -> CallToolResult {
        tools::curve_pools(Some(&input.chain)).await.to_response()
    }

    #[tool(
        description = "Get Curve router route for a swap",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn curve_router_route(
        &self,
        Parameters(input): Parameters<CurveRouteInput>,
    ) -> CallToolResult {
        tools::curve_router_route(&input.from_token, &input.to_token, Some(&input.chain))
            .await
            .to_response()
    }

    // =========================================================================
    // ALCHEMY
    // =========================================================================

    #[tool(
        description = "Get portfolio via Alchemy API",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_portfolio(
        &self,
        Parameters(input): Parameters<AlchemyPortfolioInput>,
    ) -> CallToolResult {
        tools::alchemy_portfolio(&input.address, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get token transfers via Alchemy API",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_transfers(
        &self,
        Parameters(input): Parameters<AlchemyTransfersInput>,
    ) -> CallToolResult {
        tools::alchemy_transfers(&input.address, Some(&input.network))
            .await
            .to_response()
    }

    // =========================================================================
    // COINGECKO
    // =========================================================================

    #[tool(
        description = "Get coin info from CoinGecko",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_coins_info(
        &self,
        Parameters(input): Parameters<GeckoCoinInput>,
    ) -> CallToolResult {
        tools::gecko_coins_info(&input.id).await.to_response()
    }

    #[tool(
        description = "Get simple price from CoinGecko",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_simple_price(
        &self,
        Parameters(input): Parameters<GeckoPriceInput>,
    ) -> CallToolResult {
        tools::gecko_simple_price(&input.ids, input.vs_currencies.as_deref())
            .await
            .to_response()
    }

    // =========================================================================
    // DEFILLAMA
    // =========================================================================

    #[tool(
        description = "Get protocol TVL from DefiLlama",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn llama_tvl(&self, Parameters(input): Parameters<LlamaTvlInput>) -> CallToolResult {
        tools::llama_tvl(&input.protocol).await.to_response()
    }

    #[tool(
        description = "Get yield pools from DefiLlama",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn llama_yields(
        &self,
        Parameters(_input): Parameters<LlamaYieldsInput>,
    ) -> CallToolResult {
        tools::llama_yields().await.to_response()
    }

    // =========================================================================
    // DEX AGGREGATORS
    // =========================================================================

    #[tool(
        description = "Get quote from 1inch DEX aggregator",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn oneinch_quote(
        &self,
        Parameters(input): Parameters<OneinchQuoteInput>,
    ) -> CallToolResult {
        tools::oneinch_quote(&input.src, &input.dst, &input.amount, input.chain_id)
            .await
            .to_response()
    }

    #[tool(
        description = "Get quote from 0x DEX aggregator",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn zerox_quote(&self, Parameters(input): Parameters<ZeroxQuoteInput>) -> CallToolResult {
        tools::zerox_quote(
            &input.sell_token,
            &input.buy_token,
            &input.sell_amount,
            &input.taker,
            input.allowance_holder,
            Some(&input.chain),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get quote from De¹ (formerly OpenOcean) DEX aggregator",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn openocean_quote(
        &self,
        Parameters(input): Parameters<OpenoceanQuoteInput>,
    ) -> CallToolResult {
        tools::openocean_quote(
            &input.in_token,
            &input.out_token,
            &input.amount,
            Some(&input.chain),
            Some(&input.gas_price),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get quote from CoW Swap DEX aggregator",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn cowswap_quote(
        &self,
        Parameters(input): Parameters<CowswapQuoteInput>,
    ) -> CallToolResult {
        tools::cowswap_quote(
            &input.sell_token,
            &input.buy_token,
            &input.amount,
            &input.from,
            Some(&input.chain),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get cross-chain quote from LI.FI",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn lifi_quote(&self, Parameters(input): Parameters<LifiQuoteInput>) -> CallToolResult {
        tools::lifi_quote(
            input.from_chain,
            &input.from_token,
            input.to_chain,
            &input.to_token,
            &input.amount,
            &input.from_address,
        )
        .await
        .to_response()
    }

    // =========================================================================
    // PYTH
    // =========================================================================

    #[tool(
        description = "Get price from Pyth Network oracle, latest or at a past unix time with `at` (requires PYTH_API_KEY or config_set_pyth)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn pyth_price(&self, Parameters(input): Parameters<PythPriceInput>) -> CallToolResult {
        tools::pyth_price(&input.symbols, input.at)
            .await
            .to_response()
    }

    #[tool(
        description = "Search Pyth price feeds",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn pyth_search(&self, Parameters(input): Parameters<PythSearchInput>) -> CallToolResult {
        tools::pyth_search(&input.query).await.to_response()
    }

    // =========================================================================
    // CEX (Exchange Data)
    // =========================================================================

    #[tool(
        description = "Get a 24h ticker from a centralized exchange or perp venue",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn cex_ticker(&self, Parameters(input): Parameters<CexTickerInput>) -> CallToolResult {
        tools::cex_ticker(&input.exchange, &input.symbol)
            .await
            .to_response()
    }

    #[tool(
        description = "Get the order book from a centralized exchange or perp venue",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn cex_orderbook(
        &self,
        Parameters(input): Parameters<CexOrderbookInput>,
    ) -> CallToolResult {
        tools::cex_orderbook(&input.exchange, &input.symbol, input.limit)
            .await
            .to_response()
    }

    // =========================================================================
    // SIMULATE
    // =========================================================================

    #[tool(
        description = "Simulate a contract call with full state/block override support. save=true stores the simulation in Tenderly and requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    async fn simulate_call(
        &self,
        Parameters(input): Parameters<SimulateCallInput>,
    ) -> CallToolResult {
        tools::simulate_call(
            &input.contract,
            input.sig.as_deref(),
            input.data.as_deref(),
            input.args,
            Some(&input.chain),
            // Transaction params
            input.from.as_deref(),
            input.value.as_deref(),
            input.block.as_deref(),
            input.gas.as_deref(),
            input.gas_price.as_deref(),
            // State overrides
            &input.balance_overrides,
            &input.storage_overrides,
            &input.code_overrides,
            &input.nonce_overrides,
            // Block overrides
            input.block_timestamp,
            input.block_number_override,
            input.block_gas_limit.as_deref(),
            input.block_coinbase.as_deref(),
            input.block_difficulty.as_deref(),
            input.block_base_fee.as_deref(),
            input.transaction_index,
            // L2 options
            input.l1_block_number,
            input.l1_timestamp,
            input.l1_message_sender.as_deref(),
            input.deposit_tx,
            input.system_tx,
            // Simulation options
            input.via.as_deref(),
            input.rpc_url.as_deref(),
            input.trace,
            input.decode_internal,
            input.disable_labels,
            &input.labels,
            input.evm_version.as_deref(),
            input.with_local_artifacts,
            input.rpc_timeout,
            input.no_proxy,
            &input.fork_urls,
            input.fork_block_number.as_deref(),
            input.fork_transaction_hash.as_deref(),
            input.fork_chain_id,
            input.hardfork.as_deref(),
            input.network.as_deref(),
            input.no_rate_limit,
            input.no_storage_caching,
            input.fork_timeout_ms,
            input.fork_retries,
            input.disable_block_gas_limit,
            input.enable_tx_gas_limit,
            input.estimate_gas,
            input.generate_access_list,
            input.access_list.as_deref(),
            input.simulation_type.as_deref(),
            input.network_id,
            input.save,
            // Tenderly options
            input.tenderly_account.as_deref(),
            input.tenderly_project.as_deref(),
            // Alchemy options
            input.alchemy_network.as_deref(),
            // Debug options
            input.dry_run.as_deref(),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Simulate/trace a historical transaction. With via=debug, returns a decoded call tree (contract names, function args, events) from debug_traceTransaction; set raw=true for the raw callTracer JSON",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn simulate_tx(&self, Parameters(input): Parameters<SimulateTxInput>) -> CallToolResult {
        tools::simulate_tx(tools::SimulateTxOptions {
            hash: &input.hash,
            chain: Some(&input.chain),
            via: input.via.as_deref(),
            rpc_url: input.rpc_url.as_deref(),
            trace: input.trace,
            debug: input.debug,
            quick: input.quick,
            decode_internal: input.decode_internal,
            trace_depth: input.trace_depth,
            replay_system_txs: input.replay_system_txs,
            disable_labels: input.disable_labels,
            labels: &input.labels,
            evm_version: input.evm_version.as_deref(),
            with_local_artifacts: input.with_local_artifacts,
            no_proxy: input.no_proxy,
            rpc_timeout: input.rpc_timeout,
            enable_tx_gas_limit: input.enable_tx_gas_limit,
            disable_block_gas_limit: input.disable_block_gas_limit,
            raw: input.raw,
        })
        .await
        .to_response()
    }

    // =========================================================================
    // DOCTOR (Diagnostics)
    // =========================================================================

    #[tool(
        description = "Run ethcli diagnostics to check configuration and connectivity",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn doctor(&self) -> CallToolResult {
        tools::doctor().await.to_response()
    }

    // =========================================================================
    // ACCOUNT (additional)
    // =========================================================================

    #[tool(
        description = "Get mined blocks for a validator/miner address",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn account_mined_blocks(
        &self,
        Parameters(input): Parameters<AccountAddressInput>,
    ) -> CallToolResult {
        tools::account_mined_blocks(&input.address, Some(&input.chain))
            .await
            .to_response()
    }

    // =========================================================================
    // ADDRESS BOOK
    // =========================================================================

    #[tool(
        description = "Add an address to the local address book with optional description, tags, and chain. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn address_add(&self, Parameters(input): Parameters<AddressAddInput>) -> CallToolResult {
        tools::address_add(
            &input.name,
            &input.address,
            input.description.as_deref(),
            &input.tags,
            input.for_chain.as_deref(),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Remove an address from the local address book. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn address_remove(
        &self,
        Parameters(input): Parameters<AddressNameInput>,
    ) -> CallToolResult {
        tools::address_remove(&input.name).await.to_response()
    }

    #[tool(
        description = "List all addresses in the local address book",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn address_list(&self) -> CallToolResult {
        tools::address_list().await.to_response()
    }

    #[tool(
        description = "Get an address from the local address book by name",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn address_get(&self, Parameters(input): Parameters<AddressNameInput>) -> CallToolResult {
        tools::address_get(&input.name).await.to_response()
    }

    #[tool(
        description = "Search the local address book",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn address_search(
        &self,
        Parameters(input): Parameters<AddressSearchInput>,
    ) -> CallToolResult {
        tools::address_search(&input.query).await.to_response()
    }

    #[tool(
        description = "Import addresses from a JSON file with optional overwrite. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    async fn address_import(
        &self,
        Parameters(input): Parameters<AddressImportInput>,
    ) -> CallToolResult {
        tools::address_import(&input.file, input.overwrite)
            .await
            .to_response()
    }

    #[tool(
        description = "Export addresses to JSON in the tool response",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn address_export(
        &self,
        Parameters(input): Parameters<AddressExportInput>,
    ) -> CallToolResult {
        tools::address_export(input.output.as_deref())
            .await
            .to_response()
    }

    // =========================================================================
    // BLACKLIST
    // =========================================================================

    #[tool(
        description = "Add a token to the local blacklist with optional symbol, reason, and chain. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn blacklist_add(
        &self,
        Parameters(input): Parameters<BlacklistAddInput>,
    ) -> CallToolResult {
        tools::blacklist_add(
            &input.address,
            input.symbol.as_deref(),
            input.reason.as_deref(),
            input.chain.as_deref(),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Remove an address from the local blacklist. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn blacklist_remove(
        &self,
        Parameters(input): Parameters<BlacklistAddressInput>,
    ) -> CallToolResult {
        tools::blacklist_remove(&input.address).await.to_response()
    }

    #[tool(
        description = "List all addresses in the local blacklist",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn blacklist_list(&self) -> CallToolResult {
        tools::blacklist_list().await.to_response()
    }

    #[tool(
        description = "Check if an address is in the local blacklist",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn blacklist_check(
        &self,
        Parameters(input): Parameters<BlacklistAddressInput>,
    ) -> CallToolResult {
        tools::blacklist_check(&input.address).await.to_response()
    }

    #[tool(
        description = "Scan an address against OFAC sanctions and known blacklists",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn blacklist_scan(
        &self,
        Parameters(input): Parameters<BlacklistScanInput>,
    ) -> CallToolResult {
        tools::blacklist_scan(&input.address, Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "Scan a portfolio for sanctioned/blacklisted addresses",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn blacklist_scan_portfolio(
        &self,
        Parameters(input): Parameters<BlacklistScanInput>,
    ) -> CallToolResult {
        tools::blacklist_scan_portfolio(&input.address, Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "Show the blacklist file path",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn blacklist_path(
        &self,
        Parameters(_input): Parameters<BlacklistPathInput>,
    ) -> CallToolResult {
        tools::blacklist_path().await.to_response()
    }

    // =========================================================================
    // CONTRACT (additional)
    // =========================================================================

    #[tool(
        description = "Call a contract function by name or full signature (read-only) with optional block, RPC URL, and human-readable output",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn contract_call(
        &self,
        Parameters(input): Parameters<ContractCallInput>,
    ) -> CallToolResult {
        tools::contract_call(
            &input.address,
            &input.sig,
            input.args,
            Some(&input.chain),
            input.block.as_deref(),
            input.rpc_url.as_deref(),
            input.human,
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Read a contract storage variable by name, decoded, from its verified storage layout (Sourcify), at an optional block or time. Handles packed values, mappings (nested; address, uint, int, bool, bytesN and string keys), fixed and dynamic arrays, structs (whole or one member) and strings/bytes. Proxies are followed: the implementation's layout, the proxy's storage. Use it for state no getter exposes; list=true shows the layout. Without a layout (older compilers, Vyper, unverified) it fails: use rpc_storage with a slot and cast_index for mapping slots",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn contract_storage(
        &self,
        Parameters(input): Parameters<ContractStorageInput>,
    ) -> CallToolResult {
        tools::contract_storage(
            &input.address,
            input.variable.as_deref(),
            input.keys,
            input.list,
            Some(&input.chain),
            input.block.as_deref(),
            input.rpc_url.as_deref(),
        )
        .await
        .to_response()
    }

    // =========================================================================
    // SIG (additional)
    // =========================================================================

    #[tool(
        description = "Get signature cache statistics",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn sig_cache_stats(&self) -> CallToolResult {
        tools::sig_cache_stats().await.to_response()
    }

    #[tool(
        description = "Clear the signature cache. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn sig_cache_clear(&self) -> CallToolResult {
        tools::sig_cache_clear().await.to_response()
    }

    // =========================================================================
    // CAST (additional)
    // =========================================================================

    #[tool(
        description = "Compute the CREATE address for a deployer and nonce",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn cast_compute_address(
        &self,
        Parameters(input): Parameters<CastComputeAddressInput>,
    ) -> CallToolResult {
        tools::cast_compute_address(&input.deployer, &input.nonce)
            .await
            .to_response()
    }

    #[tool(
        description = "Compute the CREATE2 address",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn cast_create2(
        &self,
        Parameters(input): Parameters<CastCreate2Input>,
    ) -> CallToolResult {
        tools::cast_create2(&input.deployer, &input.salt, &input.init_code_hash)
            .await
            .to_response()
    }

    #[tool(
        description = "Concatenate hex values",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn cast_concat(&self, Parameters(input): Parameters<CastConcatInput>) -> CallToolResult {
        tools::cast_concat(input.values).await.to_response()
    }

    #[tool(
        description = "Convert value to bytes32",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn cast_to_bytes32(
        &self,
        Parameters(input): Parameters<CastValueInput>,
    ) -> CallToolResult {
        tools::cast_to_bytes32(&input.value).await.to_response()
    }

    // =========================================================================
    // ENS (additional)
    // =========================================================================

    #[tool(
        description = "Get the resolver address for an ENS name",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn ens_resolver(
        &self,
        Parameters(input): Parameters<EnsNamehashInput>,
    ) -> CallToolResult {
        tools::ens_resolver(&input.name).await.to_response()
    }

    // =========================================================================
    // SIMULATE (additional)
    // =========================================================================

    #[tool(
        description = "Simulate a bundle of transactions",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn simulate_bundle(
        &self,
        Parameters(input): Parameters<SimulateBundleInput>,
    ) -> CallToolResult {
        tools::simulate_bundle(&input.txs, Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "List saved simulations",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn simulate_list(&self) -> CallToolResult {
        tools::simulate_list().await.to_response()
    }

    #[tool(
        description = "Get a saved simulation by ID",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn simulate_get(&self, Parameters(input): Parameters<SimulateIdInput>) -> CallToolResult {
        tools::simulate_get(&input.id).await.to_response()
    }

    #[tool(
        description = "Get simulation info by ID",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn simulate_info(
        &self,
        Parameters(input): Parameters<SimulateIdInput>,
    ) -> CallToolResult {
        tools::simulate_info(&input.id).await.to_response()
    }

    #[tool(
        description = "Share a simulation publicly. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn simulate_share(
        &self,
        Parameters(input): Parameters<SimulateIdInput>,
    ) -> CallToolResult {
        tools::simulate_share(&input.id).await.to_response()
    }

    #[tool(
        description = "Unshare a simulation. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn simulate_unshare(
        &self,
        Parameters(input): Parameters<SimulateIdInput>,
    ) -> CallToolResult {
        tools::simulate_unshare(&input.id).await.to_response()
    }

    // =========================================================================
    // TENDERLY
    // =========================================================================

    #[tool(
        description = "Simulate a transaction via Tenderly",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn tenderly_simulate(
        &self,
        Parameters(input): Parameters<TenderlySimulateInput>,
    ) -> CallToolResult {
        tools::tenderly_simulate(&input.contract, &input.data, Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "List Tenderly virtual networks",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn tenderly_vnets(&self) -> CallToolResult {
        tools::tenderly_vnets().await.to_response()
    }

    #[tool(
        description = "List Tenderly wallets",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn tenderly_wallets(&self) -> CallToolResult {
        tools::tenderly_wallets().await.to_response()
    }

    #[tool(
        description = "List Tenderly contracts",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn tenderly_contracts(&self) -> CallToolResult {
        tools::tenderly_contracts().await.to_response()
    }

    #[tool(
        description = "List Tenderly alerts",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn tenderly_alerts(&self) -> CallToolResult {
        tools::tenderly_alerts().await.to_response()
    }

    #[tool(
        description = "List Tenderly web3 actions",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn tenderly_actions(&self) -> CallToolResult {
        tools::tenderly_actions().await.to_response()
    }

    #[tool(
        description = "List supported Tenderly networks",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn tenderly_networks(&self) -> CallToolResult {
        tools::tenderly_networks().await.to_response()
    }

    #[tool(
        description = "List Tenderly notification channels",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn tenderly_channels(&self) -> CallToolResult {
        tools::tenderly_channels().await.to_response()
    }

    // =========================================================================
    // TENDERLY VNETS - Full CRUD + Simulate + Admin
    // =========================================================================

    #[tool(
        description = "Create a new Tenderly Virtual TestNet forked from a network. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    async fn tenderly_vnets_create(
        &self,
        Parameters(input): Parameters<TenderlyVnetsCreateInput>,
    ) -> CallToolResult {
        tools::tenderly_vnets_create(
            &input.slug,
            &input.name,
            input.network_id,
            input.block_number,
            input.chain_id,
            input.sync_state,
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get details of a Tenderly Virtual TestNet by ID",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn tenderly_vnets_get(
        &self,
        Parameters(input): Parameters<TenderlyVnetsIdInput>,
    ) -> CallToolResult {
        tools::tenderly_vnets_get(&input.id).await.to_response()
    }

    #[tool(
        description = "Delete one or more Tenderly Virtual TestNets. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn tenderly_vnets_delete(
        &self,
        Parameters(input): Parameters<TenderlyVnetsDeleteInput>,
    ) -> CallToolResult {
        tools::tenderly_vnets_delete(&input.ids, input.all)
            .await
            .to_response()
    }

    #[tool(
        description = "Update a Tenderly Virtual TestNet (name, slug, sync state). Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn tenderly_vnets_update(
        &self,
        Parameters(input): Parameters<TenderlyVnetsUpdateInput>,
    ) -> CallToolResult {
        tools::tenderly_vnets_update(
            &input.id,
            input.name.as_deref(),
            input.slug.as_deref(),
            input.sync_state,
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Fork an existing Tenderly Virtual TestNet. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    async fn tenderly_vnets_fork(
        &self,
        Parameters(input): Parameters<TenderlyVnetsForkInput>,
    ) -> CallToolResult {
        tools::tenderly_vnets_fork(&input.source, &input.slug, &input.name, input.block_number)
            .await
            .to_response()
    }

    #[tool(
        description = "Get RPC URLs (public and admin) for a Virtual TestNet",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn tenderly_vnets_rpc(
        &self,
        Parameters(input): Parameters<TenderlyVnetsIdInput>,
    ) -> CallToolResult {
        tools::tenderly_vnets_rpc(&input.id).await.to_response()
    }

    #[tool(
        description = "List transactions on a Virtual TestNet",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn tenderly_vnets_transactions(
        &self,
        Parameters(input): Parameters<TenderlyVnetsTransactionsInput>,
    ) -> CallToolResult {
        tools::tenderly_vnets_transactions(&input.id, input.page, input.per_page)
            .await
            .to_response()
    }

    #[tool(
        description = "Get a specific transaction from a Virtual TestNet",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn tenderly_vnets_get_transaction(
        &self,
        Parameters(input): Parameters<TenderlyVnetsGetTransactionInput>,
    ) -> CallToolResult {
        tools::tenderly_vnets_get_transaction(&input.vnet, &input.hash)
            .await
            .to_response()
    }

    #[tool(
        description = "Send a transaction to a Virtual TestNet (persists state). Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    async fn tenderly_vnets_send(
        &self,
        Parameters(input): Parameters<TenderlyVnetsSendInput>,
    ) -> CallToolResult {
        tools::tenderly_vnets_send(
            &input.vnet,
            &input.from,
            &input.to,
            input.data.as_deref(),
            input.value.as_deref(),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Simulate a transaction against a VNet's state without persisting",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn tenderly_vnets_simulate(
        &self,
        Parameters(input): Parameters<TenderlyVnetsSimulateInput>,
    ) -> CallToolResult {
        tools::tenderly_vnets_simulate(
            &input.vnet,
            &input.from,
            input.to.as_deref(),
            input.data.as_deref(),
            input.value.as_deref(),
            input.gas,
            input.gas_price.as_deref(),
            input.max_fee_per_gas.as_deref(),
            input.max_priority_fee_per_gas.as_deref(),
        )
        .await
        .to_response()
    }

    // --- VNet Admin tools ---

    #[tool(
        description = "Set ETH balance for an address on a Virtual TestNet. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn tenderly_vnets_admin_set_balance(
        &self,
        Parameters(input): Parameters<TenderlyVnetsAdminBalanceInput>,
    ) -> CallToolResult {
        tools::tenderly_vnets_admin_set_balance(&input.vnet, &input.address, &input.amount)
            .await
            .to_response()
    }

    #[tool(
        description = "Add ETH to an address balance on a Virtual TestNet. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    async fn tenderly_vnets_admin_add_balance(
        &self,
        Parameters(input): Parameters<TenderlyVnetsAdminBalanceInput>,
    ) -> CallToolResult {
        tools::tenderly_vnets_admin_add_balance(&input.vnet, &input.address, &input.amount)
            .await
            .to_response()
    }

    #[tool(
        description = "Set ERC20 token balance for a wallet on a Virtual TestNet. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn tenderly_vnets_admin_set_erc20_balance(
        &self,
        Parameters(input): Parameters<TenderlyVnetsAdminErc20Input>,
    ) -> CallToolResult {
        let Some(amount) = input.amount.as_deref() else {
            return CallToolResult::error(vec![ContentBlock::text(
                "Error: 'amount' is required for set_erc20_balance",
            )]);
        };
        tools::tenderly_vnets_admin_set_erc20_balance(
            &input.vnet,
            &input.token,
            &input.wallet,
            amount,
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Set maximum possible ERC20 token balance on a Virtual TestNet. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn tenderly_vnets_admin_set_max_erc20_balance(
        &self,
        Parameters(input): Parameters<TenderlyVnetsAdminErc20Input>,
    ) -> CallToolResult {
        tools::tenderly_vnets_admin_set_max_erc20_balance(&input.vnet, &input.token, &input.wallet)
            .await
            .to_response()
    }

    #[tool(
        description = "Advance blockchain time by seconds on a Virtual TestNet. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    async fn tenderly_vnets_admin_increase_time(
        &self,
        Parameters(input): Parameters<TenderlyVnetsAdminTimeInput>,
    ) -> CallToolResult {
        tools::tenderly_vnets_admin_increase_time(&input.vnet, input.value)
            .await
            .to_response()
    }

    #[tool(
        description = "Set timestamp for the next block on a Virtual TestNet. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn tenderly_vnets_admin_set_timestamp(
        &self,
        Parameters(input): Parameters<TenderlyVnetsAdminTimeInput>,
    ) -> CallToolResult {
        tools::tenderly_vnets_admin_set_timestamp(&input.vnet, input.value)
            .await
            .to_response()
    }

    #[tool(
        description = "Set next block timestamp without mining on a Virtual TestNet. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn tenderly_vnets_admin_set_timestamp_no_mine(
        &self,
        Parameters(input): Parameters<TenderlyVnetsAdminTimeInput>,
    ) -> CallToolResult {
        tools::tenderly_vnets_admin_set_timestamp_no_mine(&input.vnet, input.value)
            .await
            .to_response()
    }

    #[tool(
        description = "Skip a number of blocks on a Virtual TestNet. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    async fn tenderly_vnets_admin_increase_blocks(
        &self,
        Parameters(input): Parameters<TenderlyVnetsAdminBlocksInput>,
    ) -> CallToolResult {
        tools::tenderly_vnets_admin_increase_blocks(&input.vnet, input.blocks)
            .await
            .to_response()
    }

    #[tool(
        description = "Create a state snapshot on a Virtual TestNet. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    async fn tenderly_vnets_admin_snapshot(
        &self,
        Parameters(input): Parameters<TenderlyVnetsAdminVnetInput>,
    ) -> CallToolResult {
        tools::tenderly_vnets_admin_snapshot(&input.vnet)
            .await
            .to_response()
    }

    #[tool(
        description = "Revert to a previous snapshot on a Virtual TestNet. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn tenderly_vnets_admin_revert(
        &self,
        Parameters(input): Parameters<TenderlyVnetsAdminRevertInput>,
    ) -> CallToolResult {
        tools::tenderly_vnets_admin_revert(&input.vnet, &input.snapshot_id)
            .await
            .to_response()
    }

    #[tool(
        description = "Set storage at a specific slot on a Virtual TestNet. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn tenderly_vnets_admin_set_storage(
        &self,
        Parameters(input): Parameters<TenderlyVnetsAdminStorageInput>,
    ) -> CallToolResult {
        tools::tenderly_vnets_admin_set_storage(
            &input.vnet,
            &input.address,
            &input.slot,
            &input.value,
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Set bytecode at an address on a Virtual TestNet. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn tenderly_vnets_admin_set_code(
        &self,
        Parameters(input): Parameters<TenderlyVnetsAdminCodeInput>,
    ) -> CallToolResult {
        tools::tenderly_vnets_admin_set_code(&input.vnet, &input.address, &input.code)
            .await
            .to_response()
    }

    #[tool(
        description = "Send an unsigned transaction via Admin RPC on a Virtual TestNet. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    async fn tenderly_vnets_admin_send_tx(
        &self,
        Parameters(input): Parameters<TenderlyVnetsAdminSendTxInput>,
    ) -> CallToolResult {
        tools::tenderly_vnets_admin_send_tx(
            &input.vnet,
            &input.from,
            input.to.as_deref(),
            input.data.as_deref(),
            input.value.as_deref(),
            input.gas.as_deref(),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get the latest block/transaction info on a Virtual TestNet",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn tenderly_vnets_admin_get_latest(
        &self,
        Parameters(input): Parameters<TenderlyVnetsAdminVnetInput>,
    ) -> CallToolResult {
        tools::tenderly_vnets_admin_get_latest(&input.vnet)
            .await
            .to_response()
    }

    #[tool(
        description = "Simulate a transaction via tenderly_simulateTransaction RPC. Supports state overrides (balance, nonce, code, storage) and block overrides. Returns rich decoded results including logs, traces, asset changes, and state changes.",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn tenderly_vnets_admin_simulate_tx(
        &self,
        Parameters(input): Parameters<TenderlyVnetsAdminSimulateTxInput>,
    ) -> CallToolResult {
        tools::tenderly_vnets_admin_simulate_tx(
            &input.vnet,
            &input.from,
            input.to.as_deref(),
            input.data.as_deref(),
            input.value.as_deref(),
            input.gas.as_deref(),
            &input.block,
            input.state_overrides.as_deref(),
            input.block_overrides.as_deref(),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Simulate a bundle of transactions via tenderly_simulateBundle RPC. Executes multiple transactions sequentially, each seeing state changes from previous ones. Supports state and block overrides.",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn tenderly_vnets_admin_simulate_bundle(
        &self,
        Parameters(input): Parameters<TenderlyVnetsAdminSimulateBundleInput>,
    ) -> CallToolResult {
        tools::tenderly_vnets_admin_simulate_bundle(
            &input.vnet,
            &input.txs,
            input.state_overrides.as_deref(),
            input.block_overrides.as_deref(),
        )
        .await
        .to_response()
    }

    // --- Tenderly Actions Batch ---

    #[tool(
        description = "Stop multiple Tenderly web3 actions by ID. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn tenderly_actions_stop_many(
        &self,
        Parameters(input): Parameters<TenderlyActionsIdsInput>,
    ) -> CallToolResult {
        tools::tenderly_actions_stop_many(&input.ids)
            .await
            .to_response()
    }

    #[tool(
        description = "Resume multiple Tenderly web3 actions by ID. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn tenderly_actions_resume_many(
        &self,
        Parameters(input): Parameters<TenderlyActionsIdsInput>,
    ) -> CallToolResult {
        tools::tenderly_actions_resume_many(&input.ids)
            .await
            .to_response()
    }

    #[tool(
        description = "Get execution details for a Tenderly web3 action call",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn tenderly_actions_get_call(
        &self,
        Parameters(input): Parameters<TenderlyActionsGetCallInput>,
    ) -> CallToolResult {
        tools::tenderly_actions_get_call(&input.id, &input.execution_id)
            .await
            .to_response()
    }

    // --- Tenderly Alerts Batch ---

    #[tool(
        description = "Update a Tenderly alert configuration (name, type, network, addresses). Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn tenderly_alerts_update(
        &self,
        Parameters(input): Parameters<TenderlyAlertsUpdateInput>,
    ) -> CallToolResult {
        tools::tenderly_alerts_update(
            &input.id,
            &input.name,
            &input.alert_type,
            input.network.as_deref(),
            input.addresses,
        )
        .await
        .to_response()
    }

    // --- Tenderly Contracts Batch ---

    #[tool(
        description = "Remove a tag from a Tenderly contract. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn tenderly_contracts_remove_tag(
        &self,
        Parameters(input): Parameters<TenderlyContractsRemoveTagInput>,
    ) -> CallToolResult {
        tools::tenderly_contracts_remove_tag(&input.address, input.network.as_deref(), &input.tag)
            .await
            .to_response()
    }

    #[tool(
        description = "Apply a tag to multiple Tenderly contracts at once. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn tenderly_contracts_bulk_tag(
        &self,
        Parameters(input): Parameters<TenderlyContractsBulkTagInput>,
    ) -> CallToolResult {
        tools::tenderly_contracts_bulk_tag(&input.tag, &input.contract_ids)
            .await
            .to_response()
    }

    #[tool(
        description = "Encode named-variable state overrides (e.g. balances[0xHolder]) into raw storage slots for Tenderly simulations via POST /contracts/encode-states",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn tenderly_contracts_encode_state(
        &self,
        Parameters(input): Parameters<TenderlyContractsEncodeStateInput>,
    ) -> CallToolResult {
        tools::tenderly_contracts_encode_state(
            input.network.as_deref(),
            input.block_number.as_deref(),
            &input.state_json,
        )
        .await
        .to_response()
    }

    // --- Tenderly VNets Admin Batch ---

    #[tool(
        description = "Set ETH balance for multiple addresses on a Virtual TestNet. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn tenderly_vnets_admin_set_balances(
        &self,
        Parameters(input): Parameters<TenderlyVnetsAdminBatchBalanceInput>,
    ) -> CallToolResult {
        tools::tenderly_vnets_admin_set_balances(&input.vnet, &input.addresses, &input.amount)
            .await
            .to_response()
    }

    #[tool(
        description = "Add ETH to balances for multiple addresses on a Virtual TestNet. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    async fn tenderly_vnets_admin_add_balances(
        &self,
        Parameters(input): Parameters<TenderlyVnetsAdminBatchBalanceInput>,
    ) -> CallToolResult {
        tools::tenderly_vnets_admin_add_balances(&input.vnet, &input.addresses, &input.amount)
            .await
            .to_response()
    }

    #[tool(
        description = "Create an EIP-2930 access list for a transaction on a Virtual TestNet",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn tenderly_vnets_admin_create_access_list(
        &self,
        Parameters(input): Parameters<TenderlyVnetsAdminCreateAccessListInput>,
    ) -> CallToolResult {
        tools::tenderly_vnets_admin_create_access_list(
            &input.vnet,
            &input.from,
            &input.to,
            input.data.as_deref(),
            input.value.as_deref(),
            input.gas.as_deref(),
            input.block.as_deref(),
        )
        .await
        .to_response()
    }

    // =========================================================================
    // ALCHEMY (additional)
    // =========================================================================

    #[tool(
        description = "Get NFTs for an address via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_nft(
        &self,
        Parameters(input): Parameters<AlchemyPortfolioInput>,
    ) -> CallToolResult {
        tools::alchemy_nft(&input.address, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get token info via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_token(
        &self,
        Parameters(input): Parameters<AlchemyPortfolioInput>,
    ) -> CallToolResult {
        tools::alchemy_token(&input.address, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get token prices via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_prices(
        &self,
        Parameters(input): Parameters<AlchemyPricesInput>,
    ) -> CallToolResult {
        tools::alchemy_prices(&input.tokens, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Debug a transaction via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_debug(
        &self,
        Parameters(input): Parameters<AlchemyDebugInput>,
    ) -> CallToolResult {
        tools::alchemy_debug(&input.hash, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get NFT metadata by contract and token ID via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_nft_metadata(
        &self,
        Parameters(input): Parameters<AlchemyNftMetadataInput>,
    ) -> CallToolResult {
        tools::alchemy_nft_metadata(&input.contract, &input.token_id, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get floor price for an NFT collection via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_nft_floor_price(
        &self,
        Parameters(input): Parameters<AlchemyNftContractInput>,
    ) -> CallToolResult {
        tools::alchemy_nft_floor_price(&input.contract, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get owners of a specific NFT via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_nft_owners(
        &self,
        Parameters(input): Parameters<AlchemyNftMetadataInput>,
    ) -> CallToolResult {
        tools::alchemy_nft_owners(&input.contract, &input.token_id, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Check if an address holds an NFT from a contract via Alchemy (uses getNFTsForOwner)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_nft_is_holder(
        &self,
        Parameters(input): Parameters<AlchemyNftIsHolderInput>,
    ) -> CallToolResult {
        tools::alchemy_nft_is_holder(&input.address, &input.contract, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get token metadata by contract address via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_token_metadata(
        &self,
        Parameters(input): Parameters<AlchemyTokenMetadataInput>,
    ) -> CallToolResult {
        tools::alchemy_token_metadata(&input.contract, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get token allowance for owner/spender pair via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_token_allowances(
        &self,
        Parameters(input): Parameters<AlchemyTokenAllowancesInput>,
    ) -> CallToolResult {
        tools::alchemy_token_allowances(
            &input.contract,
            &input.owner,
            &input.spender,
            Some(&input.network),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get token transfers TO an address via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_transfers_to(
        &self,
        Parameters(input): Parameters<AlchemyTransfersToInput>,
    ) -> CallToolResult {
        tools::alchemy_transfers_to(
            &input.address,
            input.from_block.as_deref(),
            input.to_block.as_deref(),
            Some(&input.network),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get token prices by contract address via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_prices_by_address(
        &self,
        Parameters(input): Parameters<AlchemyPricesByAddressInput>,
    ) -> CallToolResult {
        tools::alchemy_prices_by_address(&input.addresses, Some(&input.network))
            .await
            .to_response()
    }

    // =========================================================================
    // ALCHEMY NFT (additional)
    // =========================================================================

    #[tool(
        description = "Get all owners of an NFT contract via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_nft_owners_for_contract(
        &self,
        Parameters(input): Parameters<AlchemyNftContractOwnerInput>,
    ) -> CallToolResult {
        tools::alchemy_nft_owners_for_contract(&input.contract, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get NFT contracts owned by an address via Alchemy (replaces the retired collections-for-owner)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_nft_contracts_for_owner(
        &self,
        Parameters(input): Parameters<AlchemyNftAddressInput>,
    ) -> CallToolResult {
        tools::alchemy_nft_contracts_for_owner(&input.address, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get all NFTs for a contract with pagination via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_nft_nfts_for_contract(
        &self,
        Parameters(input): Parameters<AlchemyNftForContractInput>,
    ) -> CallToolResult {
        tools::alchemy_nft_nfts_for_contract(
            &input.contract,
            input.start_token.as_deref(),
            input.limit,
            Some(&input.network),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get contract metadata for an NFT contract via Alchemy, incl. OpenSea collection data in openSeaMetadata (replaces the retired collection-metadata/search-contract-metadata)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_nft_contract_metadata(
        &self,
        Parameters(input): Parameters<AlchemyNftContractOwnerInput>,
    ) -> CallToolResult {
        tools::alchemy_nft_contract_metadata(&input.contract, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Refresh metadata for a specific NFT via Alchemy. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn alchemy_nft_refresh_metadata(
        &self,
        Parameters(input): Parameters<AlchemyNftMetadataInput>,
    ) -> CallToolResult {
        tools::alchemy_nft_refresh_metadata(&input.contract, &input.token_id, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Check if an NFT contract is spam via Alchemy (replaces the retired spam-contracts list)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_nft_is_spam(
        &self,
        Parameters(input): Parameters<AlchemyNftContractOwnerInput>,
    ) -> CallToolResult {
        tools::alchemy_nft_is_spam(&input.contract, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Report an NFT contract as spam via Alchemy. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    async fn alchemy_nft_report_spam(
        &self,
        Parameters(input): Parameters<AlchemyNftContractOwnerInput>,
    ) -> CallToolResult {
        tools::alchemy_nft_report_spam(&input.contract, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get all NFTs for a collection by slug via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_nft_nfts_for_collection(
        &self,
        Parameters(input): Parameters<AlchemyNftForCollectionInput>,
    ) -> CallToolResult {
        tools::alchemy_nft_nfts_for_collection(
            &input.slug,
            input.start_token.as_deref(),
            input.limit,
            Some(&input.network),
        )
        .await
        .to_response()
    }

    // =========================================================================
    // ALCHEMY TOKEN (additional)
    // =========================================================================

    #[tool(
        description = "Get token balances for specific tokens at an address via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_token_balances_for_tokens(
        &self,
        Parameters(input): Parameters<AlchemyTokenBalancesForTokensInput>,
    ) -> CallToolResult {
        tools::alchemy_token_balances_for_tokens(
            &input.address,
            &input.tokens,
            Some(&input.network),
        )
        .await
        .to_response()
    }

    // =========================================================================
    // ALCHEMY TRANSFERS (additional)
    // =========================================================================

    #[tool(
        description = "Get all transfers (sent and received) for an address via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_transfers_all(
        &self,
        Parameters(input): Parameters<AlchemyTransfersAllInput>,
    ) -> CallToolResult {
        tools::alchemy_transfers_all(&input.address, Some(&input.network))
            .await
            .to_response()
    }

    // =========================================================================
    // ALCHEMY PORTFOLIO (additional)
    // =========================================================================

    #[tool(
        description = "Get token info for multiple tokens via Alchemy Portfolio API",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_portfolio_token_info(
        &self,
        Parameters(input): Parameters<AlchemyPortfolioTokenInfoInput>,
    ) -> CallToolResult {
        tools::alchemy_portfolio_token_info(&input.tokens, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get NFTs owned by an address via Alchemy Portfolio API",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_portfolio_nfts(
        &self,
        Parameters(input): Parameters<AlchemyPortfolioNftsInput>,
    ) -> CallToolResult {
        tools::alchemy_portfolio_nfts(&input.address, input.with_metadata, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get NFT contracts owned by an address via Alchemy Portfolio API",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_portfolio_nft_contracts(
        &self,
        Parameters(input): Parameters<AlchemyPortfolioNftContractsInput>,
    ) -> CallToolResult {
        tools::alchemy_portfolio_nft_contracts(&input.address, Some(&input.network))
            .await
            .to_response()
    }

    // =========================================================================
    // ALCHEMY PRICES (additional)
    // =========================================================================

    #[tool(
        description = "Get token prices by symbol via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_prices_by_symbol(
        &self,
        Parameters(input): Parameters<AlchemyPricesBySymbolInput>,
    ) -> CallToolResult {
        tools::alchemy_prices_by_symbol(&input.symbols, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get historical token prices by symbol via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_prices_historical_by_symbol(
        &self,
        Parameters(input): Parameters<AlchemyPricesHistoricalBySymbolInput>,
    ) -> CallToolResult {
        tools::alchemy_prices_historical_by_symbol(
            &input.symbol,
            &input.start_time,
            &input.end_time,
            input.interval.as_deref(),
            Some(&input.network),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get historical token prices by contract address via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_prices_historical_by_address(
        &self,
        Parameters(input): Parameters<AlchemyPricesHistoricalByAddressInput>,
    ) -> CallToolResult {
        tools::alchemy_prices_historical_by_address(
            &input.address,
            &input.start_time,
            &input.end_time,
            input.interval.as_deref(),
            Some(&input.network),
        )
        .await
        .to_response()
    }

    // =========================================================================
    // ALCHEMY DEBUG (additional)
    // =========================================================================

    #[tool(
        description = "Trace a call without executing it on-chain via Alchemy debug API",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_debug_trace_call(
        &self,
        Parameters(input): Parameters<AlchemyDebugTraceCallInput>,
    ) -> CallToolResult {
        tools::alchemy_debug_trace_call(
            &input.to,
            input.block.as_deref(),
            input.from.as_deref(),
            input.data.as_deref(),
            input.value.as_deref(),
            input.gas.as_deref(),
            Some(&input.network),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Trace all transactions in a block by hash via Alchemy debug API",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_debug_trace_block_by_hash(
        &self,
        Parameters(input): Parameters<AlchemyDebugBlockHashInput>,
    ) -> CallToolResult {
        tools::alchemy_debug_trace_block_by_hash(&input.hash, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Trace all transactions in a block by number via Alchemy debug API",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_debug_trace_block_by_number(
        &self,
        Parameters(input): Parameters<AlchemyDebugBlockInput>,
    ) -> CallToolResult {
        tools::alchemy_debug_trace_block_by_number(&input.block, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get RLP-encoded block via Alchemy debug API",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_debug_get_raw_block(
        &self,
        Parameters(input): Parameters<AlchemyDebugBlockInput>,
    ) -> CallToolResult {
        tools::alchemy_debug_get_raw_block(&input.block, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get RLP-encoded block header via Alchemy debug API",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_debug_get_raw_header(
        &self,
        Parameters(input): Parameters<AlchemyDebugBlockInput>,
    ) -> CallToolResult {
        tools::alchemy_debug_get_raw_header(&input.block, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get EIP-2718 binary-encoded receipts for a block via Alchemy debug API",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_debug_get_raw_receipts(
        &self,
        Parameters(input): Parameters<AlchemyDebugBlockInput>,
    ) -> CallToolResult {
        tools::alchemy_debug_get_raw_receipts(&input.block, Some(&input.network))
            .await
            .to_response()
    }

    // =========================================================================
    // ALCHEMY TRACE (Parity-style)
    // =========================================================================

    #[tool(
        description = "Get Parity-style traces for a block via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_trace_block(
        &self,
        Parameters(input): Parameters<AlchemyTraceBlockInput>,
    ) -> CallToolResult {
        tools::alchemy_trace_block(&input.block, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Execute a call and return Parity-style traces via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_trace_call(
        &self,
        Parameters(input): Parameters<AlchemyTraceCallInput>,
    ) -> CallToolResult {
        tools::alchemy_trace_call(
            &input.to,
            input.block.as_deref(),
            input.from.as_deref(),
            input.data.as_deref(),
            input.value.as_deref(),
            input.gas.as_deref(),
            input.trace_types.as_deref(),
            Some(&input.network),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get a specific trace by position in a transaction via Alchemy (trace_get; unavailable on polygon-mainnet/polygon-amoy since 2026-08-01)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_trace_get(
        &self,
        Parameters(input): Parameters<AlchemyTraceGetInput>,
    ) -> CallToolResult {
        tools::alchemy_trace_get(&input.hash, &input.indices, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Trace a raw transaction without executing via Alchemy (trace_rawTransaction; unavailable on polygon-mainnet/polygon-amoy since 2026-08-01)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_trace_raw_transaction(
        &self,
        Parameters(input): Parameters<AlchemyTraceRawTxInput>,
    ) -> CallToolResult {
        tools::alchemy_trace_raw_transaction(
            &input.raw_tx,
            input.trace_types.as_deref(),
            Some(&input.network),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Replay all transactions in a block with traces via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_trace_replay_block_transactions(
        &self,
        Parameters(input): Parameters<AlchemyTraceReplayBlockInput>,
    ) -> CallToolResult {
        tools::alchemy_trace_replay_block_transactions(
            &input.block,
            input.trace_types.as_deref(),
            Some(&input.network),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Replay a transaction with traces via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_trace_replay_transaction(
        &self,
        Parameters(input): Parameters<AlchemyTraceReplayTxInput>,
    ) -> CallToolResult {
        tools::alchemy_trace_replay_transaction(
            &input.hash,
            input.trace_types.as_deref(),
            Some(&input.network),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get all traces for a transaction via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_trace_transaction(
        &self,
        Parameters(input): Parameters<AlchemyTraceTxInput>,
    ) -> CallToolResult {
        tools::alchemy_trace_transaction(&input.hash, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Filter traces by criteria (block range, addresses) via Alchemy (trace_filter; unavailable on polygon-mainnet/polygon-amoy since 2026-08-01)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_trace_filter(
        &self,
        Parameters(input): Parameters<AlchemyTraceFilterInput>,
    ) -> CallToolResult {
        tools::alchemy_trace_filter(
            input.from_block.as_deref(),
            input.to_block.as_deref(),
            input.from_address.as_deref(),
            input.to_address.as_deref(),
            input.after,
            input.count,
            Some(&input.network),
        )
        .await
        .to_response()
    }

    // =========================================================================
    // ALCHEMY BUNDLER (ERC-4337)
    // =========================================================================

    #[tool(
        description = "Get supported ERC-4337 entry points via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_bundler_supported_entry_points(
        &self,
        Parameters(input): Parameters<AlchemyChainOnlyInput>,
    ) -> CallToolResult {
        tools::alchemy_bundler_supported_entry_points(Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Estimate gas for an ERC-4337 UserOperation via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_bundler_estimate_gas(
        &self,
        Parameters(input): Parameters<AlchemyBundlerEstimateGasInput>,
    ) -> CallToolResult {
        tools::alchemy_bundler_estimate_gas(
            &input.user_op_json,
            input.entry_point.as_deref(),
            Some(&input.network),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get a UserOperation by hash via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_bundler_get_by_hash(
        &self,
        Parameters(input): Parameters<AlchemyBundlerHashInput>,
    ) -> CallToolResult {
        tools::alchemy_bundler_get_by_hash(&input.hash, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get a UserOperation receipt via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_bundler_get_receipt(
        &self,
        Parameters(input): Parameters<AlchemyBundlerHashInput>,
    ) -> CallToolResult {
        tools::alchemy_bundler_get_receipt(&input.hash, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get recommended max priority fee per gas via Alchemy Bundler",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_bundler_max_priority_fee(
        &self,
        Parameters(input): Parameters<AlchemyChainOnlyInput>,
    ) -> CallToolResult {
        tools::alchemy_bundler_max_priority_fee(Some(&input.network))
            .await
            .to_response()
    }

    // =========================================================================
    // ALCHEMY GAS MANAGER
    // =========================================================================

    #[tool(
        description = "List all gas manager policies via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_gas_manager_list_policies(
        &self,
        Parameters(input): Parameters<AlchemyChainOnlyInput>,
    ) -> CallToolResult {
        tools::alchemy_gas_manager_list_policies(Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get a gas manager policy by ID via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_gas_manager_get_policy(
        &self,
        Parameters(input): Parameters<AlchemyGasManagerPolicyInput>,
    ) -> CallToolResult {
        tools::alchemy_gas_manager_get_policy(&input.policy_id, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get gas manager policy statistics via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_gas_manager_policy_stats(
        &self,
        Parameters(input): Parameters<AlchemyGasManagerPolicyInput>,
    ) -> CallToolResult {
        tools::alchemy_gas_manager_policy_stats(&input.policy_id, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "List sponsorships for a gas manager policy via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_gas_manager_list_sponsorships(
        &self,
        Parameters(input): Parameters<AlchemyGasManagerPolicyInput>,
    ) -> CallToolResult {
        tools::alchemy_gas_manager_list_sponsorships(&input.policy_id, Some(&input.network))
            .await
            .to_response()
    }

    // =========================================================================
    // ALCHEMY NOTIFY
    // =========================================================================

    #[tool(
        description = "List all webhooks via Alchemy Notify",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_notify_list_webhooks(
        &self,
        Parameters(input): Parameters<AlchemyChainOnlyInput>,
    ) -> CallToolResult {
        tools::alchemy_notify_list_webhooks(Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "List addresses tracked by a webhook via Alchemy Notify",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_notify_list_addresses(
        &self,
        Parameters(input): Parameters<AlchemyNotifyWebhookInput>,
    ) -> CallToolResult {
        tools::alchemy_notify_list_addresses(&input.webhook_id, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "List NFT filters for a webhook via Alchemy Notify",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_notify_list_nft_filters(
        &self,
        Parameters(input): Parameters<AlchemyNotifyWebhookInput>,
    ) -> CallToolResult {
        tools::alchemy_notify_list_nft_filters(&input.webhook_id, Some(&input.network))
            .await
            .to_response()
    }

    // =========================================================================
    // ALCHEMY BEACON
    // =========================================================================

    #[tool(
        description = "Get Ethereum beacon chain genesis info via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_beacon_genesis(
        &self,
        Parameters(input): Parameters<AlchemyChainOnlyInput>,
    ) -> CallToolResult {
        tools::alchemy_beacon_genesis(Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get beacon chain fork schedule via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_beacon_fork_schedule(
        &self,
        Parameters(input): Parameters<AlchemyChainOnlyInput>,
    ) -> CallToolResult {
        tools::alchemy_beacon_fork_schedule(Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get beacon chain deposit contract info via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_beacon_deposit_contract(
        &self,
        Parameters(input): Parameters<AlchemyChainOnlyInput>,
    ) -> CallToolResult {
        tools::alchemy_beacon_deposit_contract(Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get beacon chain spec/config values via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_beacon_spec(
        &self,
        Parameters(input): Parameters<AlchemyChainOnlyInput>,
    ) -> CallToolResult {
        tools::alchemy_beacon_spec(Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get beacon chain block headers via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_beacon_headers(
        &self,
        Parameters(input): Parameters<AlchemyChainOnlyInput>,
    ) -> CallToolResult {
        tools::alchemy_beacon_headers(Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get a beacon chain block header by ID via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_beacon_header(
        &self,
        Parameters(input): Parameters<AlchemyBeaconBlockIdInput>,
    ) -> CallToolResult {
        tools::alchemy_beacon_header(&input.block_id, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get a beacon chain block by ID via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_beacon_block(
        &self,
        Parameters(input): Parameters<AlchemyBeaconBlockIdInput>,
    ) -> CallToolResult {
        tools::alchemy_beacon_block(&input.block_id, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get beacon chain block root via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_beacon_block_root(
        &self,
        Parameters(input): Parameters<AlchemyBeaconBlockIdInput>,
    ) -> CallToolResult {
        tools::alchemy_beacon_block_root(&input.block_id, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get beacon chain block attestations via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_beacon_block_attestations(
        &self,
        Parameters(input): Parameters<AlchemyBeaconBlockIdInput>,
    ) -> CallToolResult {
        tools::alchemy_beacon_block_attestations(&input.block_id, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get blob sidecars for a beacon chain block via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_beacon_blob_sidecars(
        &self,
        Parameters(input): Parameters<AlchemyBeaconBlockIdInput>,
    ) -> CallToolResult {
        tools::alchemy_beacon_blob_sidecars(&input.block_id, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get beacon chain state root via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_beacon_state_root(
        &self,
        Parameters(input): Parameters<AlchemyBeaconStateIdInput>,
    ) -> CallToolResult {
        tools::alchemy_beacon_state_root(&input.state_id, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get beacon chain fork info for a state via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_beacon_state_fork(
        &self,
        Parameters(input): Parameters<AlchemyBeaconStateIdInput>,
    ) -> CallToolResult {
        tools::alchemy_beacon_state_fork(&input.state_id, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get beacon chain finality checkpoints via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_beacon_finality_checkpoints(
        &self,
        Parameters(input): Parameters<AlchemyBeaconStateIdInput>,
    ) -> CallToolResult {
        tools::alchemy_beacon_finality_checkpoints(&input.state_id, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get beacon chain validators for a state via Alchemy (filter by id or status; one is required)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_beacon_validators(
        &self,
        Parameters(input): Parameters<AlchemyBeaconValidatorsInput>,
    ) -> CallToolResult {
        tools::alchemy_beacon_validators(
            &input.state_id,
            input.id.as_deref(),
            input.status.as_deref(),
            Some(&input.network),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get a specific beacon chain validator via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_beacon_validator(
        &self,
        Parameters(input): Parameters<AlchemyBeaconValidatorInput>,
    ) -> CallToolResult {
        tools::alchemy_beacon_validator(&input.state_id, &input.validator_id, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get beacon chain validator balances for a state via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_beacon_validator_balances(
        &self,
        Parameters(input): Parameters<AlchemyBeaconValidatorBalancesInput>,
    ) -> CallToolResult {
        tools::alchemy_beacon_validator_balances(&input.state_id, &input.id, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get beacon chain sync committees for a state via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_beacon_sync_committees(
        &self,
        Parameters(input): Parameters<AlchemyBeaconStateEpochInput>,
    ) -> CallToolResult {
        tools::alchemy_beacon_sync_committees(&input.state_id, input.epoch, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get RANDAO value for a beacon chain state via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_beacon_randao(
        &self,
        Parameters(input): Parameters<AlchemyBeaconStateEpochInput>,
    ) -> CallToolResult {
        tools::alchemy_beacon_randao(&input.state_id, input.epoch, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get beacon chain pool attestations via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_beacon_pool_attestations(
        &self,
        Parameters(input): Parameters<AlchemyChainOnlyInput>,
    ) -> CallToolResult {
        tools::alchemy_beacon_pool_attestations(Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get voluntary exits in the beacon chain pool via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_beacon_voluntary_exits(
        &self,
        Parameters(input): Parameters<AlchemyChainOnlyInput>,
    ) -> CallToolResult {
        tools::alchemy_beacon_voluntary_exits(Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get beacon chain block rewards via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_beacon_block_rewards(
        &self,
        Parameters(input): Parameters<AlchemyBeaconBlockIdInput>,
    ) -> CallToolResult {
        tools::alchemy_beacon_block_rewards(&input.block_id, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get beacon chain node sync status via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_beacon_syncing(
        &self,
        Parameters(input): Parameters<AlchemyChainOnlyInput>,
    ) -> CallToolResult {
        tools::alchemy_beacon_syncing(Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get beacon chain node version via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_beacon_version(
        &self,
        Parameters(input): Parameters<AlchemyChainOnlyInput>,
    ) -> CallToolResult {
        tools::alchemy_beacon_version(Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get beacon chain peers via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_beacon_peers(
        &self,
        Parameters(input): Parameters<AlchemyChainOnlyInput>,
    ) -> CallToolResult {
        tools::alchemy_beacon_peers(Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get beacon chain peer count via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_beacon_peer_count(
        &self,
        Parameters(input): Parameters<AlchemyChainOnlyInput>,
    ) -> CallToolResult {
        tools::alchemy_beacon_peer_count(Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get attester duties for an epoch via Alchemy beacon API",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_beacon_attester_duties(
        &self,
        Parameters(input): Parameters<AlchemyBeaconDutiesInput>,
    ) -> CallToolResult {
        tools::alchemy_beacon_attester_duties(&input.epoch, &input.validators, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get proposer duties for an epoch via Alchemy beacon API",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_beacon_proposer_duties(
        &self,
        Parameters(input): Parameters<AlchemyBeaconEpochInput>,
    ) -> CallToolResult {
        tools::alchemy_beacon_proposer_duties(&input.epoch, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get sync duties for an epoch via Alchemy beacon API",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_beacon_sync_duties(
        &self,
        Parameters(input): Parameters<AlchemyBeaconDutiesInput>,
    ) -> CallToolResult {
        tools::alchemy_beacon_sync_duties(&input.epoch, &input.validators, Some(&input.network))
            .await
            .to_response()
    }

    // =========================================================================
    // ALCHEMY SOLANA
    // =========================================================================

    #[tool(
        description = "Get a single Solana asset by ID via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_solana_get_asset(
        &self,
        Parameters(input): Parameters<AlchemySolanaAssetInput>,
    ) -> CallToolResult {
        tools::alchemy_solana_get_asset(&input.id, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get multiple Solana assets by IDs via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_solana_get_assets(
        &self,
        Parameters(input): Parameters<AlchemySolanaAssetsInput>,
    ) -> CallToolResult {
        tools::alchemy_solana_get_assets(&input.ids, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get proof for a compressed Solana asset via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_solana_get_asset_proof(
        &self,
        Parameters(input): Parameters<AlchemySolanaAssetInput>,
    ) -> CallToolResult {
        tools::alchemy_solana_get_asset_proof(&input.id, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get proofs for multiple compressed Solana assets via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_solana_get_asset_proofs(
        &self,
        Parameters(input): Parameters<AlchemySolanaAssetsInput>,
    ) -> CallToolResult {
        tools::alchemy_solana_get_asset_proofs(&input.ids, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get Solana assets owned by an address via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_solana_get_assets_by_owner(
        &self,
        Parameters(input): Parameters<AlchemySolanaOwnerInput>,
    ) -> CallToolResult {
        tools::alchemy_solana_get_assets_by_owner(
            &input.owner,
            input.page,
            input.limit,
            Some(&input.network),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get Solana assets by creator address via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_solana_get_assets_by_creator(
        &self,
        Parameters(input): Parameters<AlchemySolanaAddressInput>,
    ) -> CallToolResult {
        tools::alchemy_solana_get_assets_by_creator(&input.address, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get Solana assets by authority address via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_solana_get_assets_by_authority(
        &self,
        Parameters(input): Parameters<AlchemySolanaAddressInput>,
    ) -> CallToolResult {
        tools::alchemy_solana_get_assets_by_authority(&input.address, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get Solana assets by group (e.g., collection) via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_solana_get_assets_by_group(
        &self,
        Parameters(input): Parameters<AlchemySolanaGroupInput>,
    ) -> CallToolResult {
        tools::alchemy_solana_get_assets_by_group(
            &input.group_key,
            &input.group_value,
            Some(&input.network),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get Solana token accounts via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_solana_get_token_accounts(
        &self,
        Parameters(input): Parameters<AlchemySolanaTokenAccountsInput>,
    ) -> CallToolResult {
        tools::alchemy_solana_get_token_accounts(
            input.owner.as_deref(),
            input.mint.as_deref(),
            Some(&input.network),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get Solana NFT editions via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_solana_get_nft_editions(
        &self,
        Parameters(input): Parameters<AlchemySolanaMintInput>,
    ) -> CallToolResult {
        tools::alchemy_solana_get_nft_editions(&input.mint, Some(&input.network))
            .await
            .to_response()
    }

    #[tool(
        description = "Get Solana asset signatures (transactions) via Alchemy",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn alchemy_solana_get_asset_signatures(
        &self,
        Parameters(input): Parameters<AlchemySolanaAssetInput>,
    ) -> CallToolResult {
        tools::alchemy_solana_get_asset_signatures(&input.id, Some(&input.network))
            .await
            .to_response()
    }

    // =========================================================================
    // COINGECKO (additional)
    // =========================================================================

    #[tool(
        description = "Get global crypto market data from CoinGecko",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_global(&self) -> CallToolResult {
        tools::gecko_global().await.to_response()
    }

    #[tool(
        description = "Get NFT collection info from CoinGecko",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_nfts(&self, Parameters(input): Parameters<GeckoNftInput>) -> CallToolResult {
        tools::gecko_nfts(&input.id).await.to_response()
    }

    #[tool(
        description = "Get on-chain token info from CoinGecko",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_onchain(
        &self,
        Parameters(input): Parameters<GeckoOnchainInput>,
    ) -> CallToolResult {
        tools::gecko_onchain(&input.network, &input.address)
            .await
            .to_response()
    }

    // --- Gecko Simple (additional) ---

    #[tool(
        description = "Get token price by contract address from CoinGecko",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_simple_token_price(
        &self,
        Parameters(input): Parameters<GeckoTokenPriceInput>,
    ) -> CallToolResult {
        tools::gecko_simple_token_price(&input.platform, &input.addresses, input.vs.as_deref())
            .await
            .to_response()
    }

    #[tool(
        description = "List supported vs currencies from CoinGecko",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_simple_currencies(&self) -> CallToolResult {
        tools::gecko_simple_currencies().await.to_response()
    }

    // --- Gecko Coins (additional) ---

    #[tool(
        description = "List all coins from CoinGecko",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_coins_list(
        &self,
        Parameters(input): Parameters<GeckoCoinsListInput>,
    ) -> CallToolResult {
        tools::gecko_coins_list(input.with_platforms)
            .await
            .to_response()
    }

    #[tool(
        description = "Get coin market data from CoinGecko",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_coins_markets(
        &self,
        Parameters(input): Parameters<GeckoCoinsMarketsInput>,
    ) -> CallToolResult {
        tools::gecko_coins_markets(input.vs_currency.as_deref())
            .await
            .to_response()
    }

    #[tool(
        description = "Get coin exchange tickers from CoinGecko (Analyst plan or above; on lower plans the coin data tool includes the top 100)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_coins_tickers(
        &self,
        Parameters(input): Parameters<GeckoCoinInput>,
    ) -> CallToolResult {
        tools::gecko_coins_tickers(&input.id).await.to_response()
    }

    #[tool(
        description = "Get coin market chart data from CoinGecko",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_coins_chart(
        &self,
        Parameters(input): Parameters<GeckoCoinsChartInput>,
    ) -> CallToolResult {
        tools::gecko_coins_chart(&input.id, input.vs.as_deref(), input.days.as_deref())
            .await
            .to_response()
    }

    #[tool(
        description = "Get coin OHLC candlestick data from CoinGecko",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_coins_ohlc(
        &self,
        Parameters(input): Parameters<GeckoCoinsOhlcInput>,
    ) -> CallToolResult {
        tools::gecko_coins_ohlc(&input.id, input.vs.as_deref(), input.days.as_deref())
            .await
            .to_response()
    }

    #[tool(
        description = "Get coin historical data for a specific date from CoinGecko",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_coins_history(
        &self,
        Parameters(input): Parameters<GeckoCoinsHistoryInput>,
    ) -> CallToolResult {
        tools::gecko_coins_history(&input.id, &input.date)
            .await
            .to_response()
    }

    #[tool(
        description = "Get top gainers and losers from CoinGecko",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_coins_top_movers(
        &self,
        Parameters(input): Parameters<GeckoCoinsTopMoversInput>,
    ) -> CallToolResult {
        tools::gecko_coins_top_movers(input.vs.as_deref(), input.duration.as_deref())
            .await
            .to_response()
    }

    #[tool(
        description = "Get recently added coins from CoinGecko",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_coins_new(&self) -> CallToolResult {
        tools::gecko_coins_new().await.to_response()
    }

    #[tool(
        description = "Get coin data by contract address from CoinGecko",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_coins_by_contract(
        &self,
        Parameters(input): Parameters<GeckoContractInput>,
    ) -> CallToolResult {
        tools::gecko_coins_by_contract(&input.platform, &input.address)
            .await
            .to_response()
    }

    // --- Gecko Global (additional) ---

    #[tool(
        description = "Ping CoinGecko API status",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_global_ping(&self) -> CallToolResult {
        tools::gecko_global_ping().await.to_response()
    }

    #[tool(
        description = "Get global DeFi market data from CoinGecko",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_global_defi(&self) -> CallToolResult {
        tools::gecko_global_defi().await.to_response()
    }

    #[tool(
        description = "Get trending coins, NFTs, and categories from CoinGecko",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_global_trending(&self) -> CallToolResult {
        tools::gecko_global_trending().await.to_response()
    }

    #[tool(
        description = "Search coins, exchanges, categories, and NFTs on CoinGecko",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_global_search(
        &self,
        Parameters(input): Parameters<GeckoSearchInput>,
    ) -> CallToolResult {
        tools::gecko_global_search(&input.query).await.to_response()
    }

    #[tool(
        description = "Get BTC exchange rates from CoinGecko",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_global_exchange_rates(&self) -> CallToolResult {
        tools::gecko_global_exchange_rates().await.to_response()
    }

    #[tool(
        description = "List asset platforms (blockchains) from CoinGecko",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_global_platforms(&self) -> CallToolResult {
        tools::gecko_global_platforms().await.to_response()
    }

    // --- Gecko NFTs (additional) ---

    #[tool(
        description = "List NFT collections from CoinGecko",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_nfts_list(&self) -> CallToolResult {
        tools::gecko_nfts_list().await.to_response()
    }

    #[tool(
        description = "Get NFT collection by contract address from CoinGecko",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_nfts_by_contract(
        &self,
        Parameters(input): Parameters<GeckoContractInput>,
    ) -> CallToolResult {
        tools::gecko_nfts_by_contract(&input.platform, &input.address)
            .await
            .to_response()
    }

    #[tool(
        description = "Get NFT markets data from CoinGecko",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_nfts_markets(&self) -> CallToolResult {
        tools::gecko_nfts_markets().await.to_response()
    }

    #[tool(
        description = "Get NFT collection tickers from CoinGecko",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_nfts_tickers(
        &self,
        Parameters(input): Parameters<GeckoNftInput>,
    ) -> CallToolResult {
        tools::gecko_nfts_tickers(&input.id).await.to_response()
    }

    // --- Gecko Onchain (additional) ---

    #[tool(
        description = "List supported onchain networks from CoinGecko",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_onchain_networks(&self) -> CallToolResult {
        tools::gecko_onchain_networks().await.to_response()
    }

    #[tool(
        description = "List DEXes on a network from CoinGecko",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_onchain_dexes(
        &self,
        Parameters(input): Parameters<GeckoOnchainNetworkInput>,
    ) -> CallToolResult {
        tools::gecko_onchain_dexes(&input.network)
            .await
            .to_response()
    }

    #[tool(
        description = "Get trending pools from CoinGecko onchain data",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_onchain_trending_pools(
        &self,
        Parameters(input): Parameters<GeckoOnchainOptionalNetworkInput>,
    ) -> CallToolResult {
        tools::gecko_onchain_trending_pools(input.network.as_deref())
            .await
            .to_response()
    }

    #[tool(
        description = "Get top pools from CoinGecko onchain data",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_onchain_top_pools(
        &self,
        Parameters(input): Parameters<GeckoOnchainOptionalNetworkInput>,
    ) -> CallToolResult {
        tools::gecko_onchain_top_pools(input.network.as_deref())
            .await
            .to_response()
    }

    #[tool(
        description = "Get new pools from CoinGecko onchain data",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_onchain_new_pools(
        &self,
        Parameters(input): Parameters<GeckoOnchainOptionalNetworkInput>,
    ) -> CallToolResult {
        tools::gecko_onchain_new_pools(input.network.as_deref())
            .await
            .to_response()
    }

    #[tool(
        description = "Get onchain token data from CoinGecko",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_onchain_token(
        &self,
        Parameters(input): Parameters<GeckoOnchainInput>,
    ) -> CallToolResult {
        tools::gecko_onchain_token_info(&input.network, &input.address)
            .await
            .to_response()
    }

    #[tool(
        description = "Get onchain token prices from CoinGecko",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_onchain_token_price(
        &self,
        Parameters(input): Parameters<GeckoOnchainTokenPriceInput>,
    ) -> CallToolResult {
        tools::gecko_onchain_token_price(&input.network, &input.addresses)
            .await
            .to_response()
    }

    #[tool(
        description = "Get pools for a token from CoinGecko onchain data",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_onchain_token_pools(
        &self,
        Parameters(input): Parameters<GeckoOnchainInput>,
    ) -> CallToolResult {
        tools::gecko_onchain_token_pools(&input.network, &input.address)
            .await
            .to_response()
    }

    #[tool(
        description = "Get pool OHLCV candlestick data from CoinGecko onchain",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_onchain_pool_ohlcv(
        &self,
        Parameters(input): Parameters<GeckoOnchainPoolOhlcvInput>,
    ) -> CallToolResult {
        tools::gecko_onchain_pool_ohlcv(&input.network, &input.address, input.timeframe.as_deref())
            .await
            .to_response()
    }

    #[tool(
        description = "Search pools on CoinGecko onchain",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_onchain_search_pools(
        &self,
        Parameters(input): Parameters<GeckoSearchInput>,
    ) -> CallToolResult {
        tools::gecko_onchain_search_pools(&input.query)
            .await
            .to_response()
    }

    #[tool(
        description = "Get token prices across networks in one request from CoinGecko onchain data (Enterprise plan)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_onchain_token_price_multi(
        &self,
        Parameters(input): Parameters<GeckoOnchainTokenPriceMultiInput>,
    ) -> CallToolResult {
        tools::gecko_onchain_token_price_multi(
            &input.tokens,
            input.market_cap,
            input.volume,
            input.price_change,
            input.reserve,
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get token data across networks in one request from CoinGecko onchain data (Enterprise plan)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_onchain_tokens_multi(
        &self,
        Parameters(input): Parameters<GeckoOnchainTokensMultiInput>,
    ) -> CallToolResult {
        tools::gecko_onchain_tokens_multi(&input.tokens, input.top_pools, input.composition)
            .await
            .to_response()
    }

    #[tool(
        description = "Get trades for a pool from CoinGecko onchain data (recent trades keyless; from/to ranges need the Analyst plan)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_onchain_pool_trades(
        &self,
        Parameters(input): Parameters<GeckoOnchainPoolTradesInput>,
    ) -> CallToolResult {
        tools::gecko_onchain_pool_trades(
            &input.network,
            &input.address,
            input.from.as_deref(),
            input.to.as_deref(),
            input.period.as_deref(),
            input.token.as_deref(),
            input.min_volume_usd,
            input.cursor.as_deref(),
            input.per_page,
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get trades for a token across all its pools from CoinGecko onchain data (paid API; from/to ranges need the Analyst plan)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_onchain_token_trades(
        &self,
        Parameters(input): Parameters<GeckoOnchainTokenTradesInput>,
    ) -> CallToolResult {
        tools::gecko_onchain_token_trades(
            &input.network,
            &input.address,
            input.from.as_deref(),
            input.to.as_deref(),
            input.period.as_deref(),
            input.min_volume_usd,
            input.cursor.as_deref(),
            input.per_page,
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get a coin's supply breakdown from CoinGecko (Analyst plan or above)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_coins_supply_breakdown(
        &self,
        Parameters(input): Parameters<GeckoCoinInput>,
    ) -> CallToolResult {
        tools::gecko_coins_supply_breakdown(&input.id)
            .await
            .to_response()
    }

    #[tool(
        description = "List tokenized real-world assets (stocks, commodities, ETFs) from CoinGecko",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_rwas_list(
        &self,
        Parameters(input): Parameters<GeckoRwasListInput>,
    ) -> CallToolResult {
        tools::gecko_rwas_list(input.asset_type.as_deref())
            .await
            .to_response()
    }

    #[tool(
        description = "Get tokenized real-world assets with price, market cap, volume and price changes from CoinGecko",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_rwas_markets(
        &self,
        Parameters(input): Parameters<GeckoRwasMarketsInput>,
    ) -> CallToolResult {
        tools::gecko_rwas_markets(
            input.asset_type.as_deref(),
            input.ids.as_deref(),
            input.issuer.as_deref(),
            input.order.as_deref(),
            input.per_page,
            input.page,
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get a tokenized real-world asset's metadata from CoinGecko (full=true adds tokens and market data)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_rwas_get(
        &self,
        Parameters(input): Parameters<GeckoRwasGetInput>,
    ) -> CallToolResult {
        tools::gecko_rwas_get(&input.id, input.full)
            .await
            .to_response()
    }

    #[tool(
        description = "List tokenized real-world asset issuers from CoinGecko",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_rwas_issuers(&self) -> CallToolResult {
        tools::gecko_rwas_issuers().await.to_response()
    }

    #[tool(
        description = "Get a tokenized real-world asset issuer's market data and tokens from CoinGecko",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_rwas_issuer(
        &self,
        Parameters(input): Parameters<GeckoRwasIdInput>,
    ) -> CallToolResult {
        tools::gecko_rwas_issuer(&input.id).await.to_response()
    }

    #[tool(
        description = "Get CEX and DEX tickers of the tokens tracking a real-world asset from CoinGecko (Basic plan or above)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_rwas_tickers(
        &self,
        Parameters(input): Parameters<GeckoRwasTickersInput>,
    ) -> CallToolResult {
        tools::gecko_rwas_tickers(&input.id, input.page, input.order.as_deref(), input.depth)
            .await
            .to_response()
    }

    #[tool(
        description = "Get historical tokenized price, market cap and volume of a real-world asset from CoinGecko (Basic plan or above)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_rwas_chart(
        &self,
        Parameters(input): Parameters<GeckoRwasChartInput>,
    ) -> CallToolResult {
        tools::gecko_rwas_chart(&input.id, input.days.as_deref(), input.interval.as_deref())
            .await
            .to_response()
    }

    #[tool(
        description = "Get a wallet's token balances across networks from CoinGecko onchain data (Analyst plan or above)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_wallets_balances(
        &self,
        Parameters(input): Parameters<GeckoWalletsBalancesInput>,
    ) -> CallToolResult {
        tools::gecko_wallets_balances(
            &input.address,
            &input.networks,
            input.sort.as_deref(),
            input.min_value_usd,
            input.page,
            input.per_page,
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get a wallet's token transfers on one network from CoinGecko onchain data (Analyst plan or above)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_wallets_transfers(
        &self,
        Parameters(input): Parameters<GeckoWalletsTransfersInput>,
    ) -> CallToolResult {
        tools::gecko_wallets_transfers(
            &input.network,
            &input.address,
            input.token.as_deref(),
            input.from.as_deref(),
            input.to.as_deref(),
            input.direction.as_deref(),
            input.cursor.as_deref(),
            input.per_page,
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get a wallet's DEX trades on one network from CoinGecko onchain data (Analyst plan or above)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_wallets_trades(
        &self,
        Parameters(input): Parameters<GeckoWalletsTradesInput>,
    ) -> CallToolResult {
        tools::gecko_wallets_trades(
            &input.network,
            &input.address,
            input.token.as_deref(),
            input.from.as_deref(),
            input.to.as_deref(),
            input.cursor.as_deref(),
            input.per_page,
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get a wallet's realized and unrealized PnL across networks from CoinGecko onchain data (Analyst plan or above)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_wallets_pnl(
        &self,
        Parameters(input): Parameters<GeckoWalletsPnlInput>,
    ) -> CallToolResult {
        tools::gecko_wallets_pnl(
            &input.address,
            &input.networks,
            input.sort.as_deref(),
            input.page,
            input.per_page,
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get latest crypto news and guides from CoinGecko (Analyst plan or above)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_news(&self, Parameters(input): Parameters<GeckoNewsInput>) -> CallToolResult {
        tools::gecko_news(
            input.coin.as_deref(),
            input.language.as_deref(),
            input.news_type.as_deref(),
            input.page,
            input.per_page,
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get latest coin insights from CoinGecko (Analyst plan or above)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn gecko_insights(
        &self,
        Parameters(input): Parameters<GeckoInsightsInput>,
    ) -> CallToolResult {
        tools::gecko_insights(
            input.coin.as_deref(),
            input.from.as_deref(),
            input.to.as_deref(),
            input.page,
            input.per_page,
        )
        .await
        .to_response()
    }

    // =========================================================================
    // GOPLUS (additional)
    // =========================================================================

    #[tool(
        description = "Batch check multiple token addresses via GoPlus",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn goplus_token_batch(
        &self,
        Parameters(input): Parameters<GoplusBatchInput>,
    ) -> CallToolResult {
        tools::goplus_token_batch(&input.addresses, input.chain_id)
            .await
            .to_response()
    }

    #[tool(
        description = "List supported chains for GoPlus",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn goplus_chains(&self) -> CallToolResult {
        tools::goplus_chains().await.to_response()
    }

    // =========================================================================
    // SOLODIT (additional)
    // =========================================================================

    #[tool(
        description = "Get Solodit API rate limit status",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn solodit_rate_limit(&self) -> CallToolResult {
        tools::solodit_rate_limit().await.to_response()
    }

    #[tool(
        description = "List available Solodit tags",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn solodit_tags(&self) -> CallToolResult {
        tools::solodit_tags().await.to_response()
    }

    #[tool(
        description = "List audit firms on Solodit",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn solodit_firms(&self) -> CallToolResult {
        tools::solodit_firms().await.to_response()
    }

    // =========================================================================
    // DEFILLAMA (additional)
    // =========================================================================

    #[tool(
        description = "Get token prices from DefiLlama",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn llama_coins(&self, Parameters(input): Parameters<LlamaCoinsInput>) -> CallToolResult {
        tools::llama_coins(&input.addresses).await.to_response()
    }

    #[tool(
        description = "Get DEX volumes from DefiLlama",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn llama_volumes(
        &self,
        Parameters(input): Parameters<LlamaProtocolInput>,
    ) -> CallToolResult {
        tools::llama_volumes(&input.protocol).await.to_response()
    }

    #[tool(
        description = "Get protocol fees from DefiLlama",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn llama_fees(
        &self,
        Parameters(input): Parameters<LlamaProtocolInput>,
    ) -> CallToolResult {
        tools::llama_fees(&input.protocol).await.to_response()
    }

    #[tool(
        description = "Get stablecoin data from DefiLlama",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn llama_stablecoins(&self) -> CallToolResult {
        tools::llama_stablecoins().await.to_response()
    }

    #[tool(
        description = "Get DefiLlama yields v2 earn pools, filtered and paginated (requires DEFILLAMA_API_KEY)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn llama_yields_earn(
        &self,
        Parameters(input): Parameters<LlamaYieldsEarnInput>,
    ) -> CallToolResult {
        tools::llama_yields_earn(
            input.chain.as_deref(),
            input.protocol.as_deref(),
            input.stablecoin,
            input.single_asset,
            input.min_tvl,
            input.page,
            input.limit,
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get daily history of a DefiLlama yields v2 earn pool, oldest first (requires DEFILLAMA_API_KEY)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn llama_yields_earn_history(
        &self,
        Parameters(input): Parameters<LlamaYieldsHistoryInput>,
    ) -> CallToolResult {
        tools::llama_yields_earn_history(&input.id, input.range.as_deref())
            .await
            .to_response()
    }

    #[tool(
        description = "Get measured (verified) yield of every simulated DefiLlama earn pool (requires DEFILLAMA_API_KEY)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn llama_yields_verified(&self) -> CallToolResult {
        tools::llama_yields_verified().await.to_response()
    }

    #[tool(
        description = "Get measured yield of one DefiLlama earn pool, with the simulated on-chain calls (requires DEFILLAMA_API_KEY)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn llama_yields_verified_pool(
        &self,
        Parameters(input): Parameters<LlamaYieldsIdInput>,
    ) -> CallToolResult {
        tools::llama_yields_verified_pool(&input.id)
            .await
            .to_response()
    }

    #[tool(
        description = "Get daily measured history of a DefiLlama earn pool, oldest first (requires DEFILLAMA_API_KEY)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn llama_yields_verified_history(
        &self,
        Parameters(input): Parameters<LlamaYieldsHistoryInput>,
    ) -> CallToolResult {
        tools::llama_yields_verified_history(&input.id, input.range.as_deref())
            .await
            .to_response()
    }

    #[tool(
        description = "Get latest data for every DefiLlama borrow market (requires DEFILLAMA_API_KEY)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn llama_yields_borrow_markets(&self) -> CallToolResult {
        tools::llama_yields_borrow_markets().await.to_response()
    }

    #[tool(
        description = "Get daily borrow-side history of a DefiLlama borrow market, oldest first (requires DEFILLAMA_API_KEY)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn llama_yields_borrow_history(
        &self,
        Parameters(input): Parameters<LlamaYieldsHistoryInput>,
    ) -> CallToolResult {
        tools::llama_yields_borrow_history(&input.id, input.range.as_deref())
            .await
            .to_response()
    }

    #[tool(
        description = "Get every DefiLlama borrowing route: a collateral position paired with a debt market (requires DEFILLAMA_API_KEY)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn llama_yields_borrow_routes(&self) -> CallToolResult {
        tools::llama_yields_borrow_routes().await.to_response()
    }

    #[tool(
        description = "Get every DefiLlama leveraged looping strategy (requires DEFILLAMA_API_KEY)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn llama_yields_loops(&self) -> CallToolResult {
        tools::llama_yields_loops().await.to_response()
    }

    // =========================================================================
    // MORALIS TOKEN
    // =========================================================================

    #[tool(
        description = "Get token metadata via Moralis (name, symbol, decimals, supply)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_token_metadata(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_token_metadata(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get token price via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_token_price(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_token_price(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get top token holders via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_token_holders(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_token_holders(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get token DEX pairs via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_token_pairs(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_token_pairs(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get token transfers via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_token_transfers(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_token_transfers(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    // =========================================================================
    // MORALIS WALLET
    // =========================================================================

    #[tool(
        description = "Get native token balance (ETH, MATIC, etc.) via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_wallet_balance(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_wallet_balance(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get ERC20 token balances for a wallet via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_wallet_tokens(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_wallet_tokens(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get decoded wallet transaction history via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_wallet_history(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_wallet_history(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get wallet net worth across all chains via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_wallet_net_worth(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_wallet_net_worth(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    // =========================================================================
    // MORALIS RESOLVE
    // =========================================================================

    #[tool(
        description = "Resolve ENS/domain name to address via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_resolve_domain(
        &self,
        Parameters(input): Parameters<MoralisDomainInput>,
    ) -> CallToolResult {
        tools::moralis_resolve_domain(&input.domain, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Reverse lookup address to ENS/domain via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_resolve_address(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_resolve_address(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    // =========================================================================
    // MORALIS WALLET (additional)
    // =========================================================================

    #[tool(
        description = "Get wallet transactions via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_wallet_transactions(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_wallet_transactions(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get chains where a wallet has been active via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_wallet_active_chains(
        &self,
        Parameters(input): Parameters<MoralisWalletActiveChainsInput>,
    ) -> CallToolResult {
        tools::moralis_wallet_active_chains(&input.address, input.chains.as_deref())
            .await
            .to_response()
    }

    #[tool(
        description = "Get token approvals for a wallet via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_wallet_approvals(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_wallet_approvals(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get wallet stats (transaction counts, volumes) via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_wallet_stats(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_wallet_stats(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get wallet profitability summary via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_wallet_profitability(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_wallet_profitability(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    // =========================================================================
    // MORALIS TOKEN (additional)
    // =========================================================================

    #[tool(
        description = "Get token swaps/trades via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_token_swaps(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_token_swaps(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Search for tokens by name or symbol via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_token_search(
        &self,
        Parameters(input): Parameters<MoralisSearchInput>,
    ) -> CallToolResult {
        tools::moralis_token_search(&input.query, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get trending tokens via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_token_trending(
        &self,
        Parameters(input): Parameters<MoralisChainOnlyInput>,
    ) -> CallToolResult {
        tools::moralis_token_trending(Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get OHLCV candlestick data for a token pair via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_token_pair_ohlcv(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_token_pair_ohlcv(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get pair stats (volume, liquidity, price change) via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_token_pair_stats(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_token_pair_stats(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    // =========================================================================
    // MORALIS NFT
    // =========================================================================

    #[tool(
        description = "Get NFTs owned by a wallet via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_nft_list(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_nft_list(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get NFT metadata (name, image, attributes) via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_nft_metadata(
        &self,
        Parameters(input): Parameters<MoralisNftMetadataInput>,
    ) -> CallToolResult {
        tools::moralis_nft_metadata(&input.contract, &input.token_id, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get NFT transfers for a wallet or contract via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_nft_transfers(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_nft_transfers(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get NFT collection metadata via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_nft_collection(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_nft_collection(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get NFT collection stats (volume, sales, floor price) via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_nft_collection_stats(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_nft_collection_stats(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get owners of an NFT collection via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_nft_owners(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_nft_owners(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get NFT trades/sales history via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_nft_trades(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_nft_trades(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get NFT collection floor price via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_nft_floor_price(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_nft_floor_price(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    // =========================================================================
    // MORALIS WALLET (new)
    // =========================================================================

    #[tool(
        description = "Get profitability breakdown by token for a wallet via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_wallet_profitability_tokens(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_wallet_profitability_tokens(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get native balances for multiple wallets in batch (comma-separated addresses) via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_wallet_multiple_balances(
        &self,
        Parameters(input): Parameters<MoralisAddressesInput>,
    ) -> CallToolResult {
        tools::moralis_wallet_multiple_balances(&input.addresses, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get wallet insight from Moralis: age, activity, transfer counts, counterparties, gas and swap volume (all chains unless chains is set)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_wallet_insight(
        &self,
        Parameters(input): Parameters<MoralisWalletInsightInput>,
    ) -> CallToolResult {
        tools::moralis_wallet_insight(
            &input.address,
            input.chains.as_deref(),
            input.chain_breakdown,
        )
        .await
        .to_response()
    }

    // =========================================================================
    // MORALIS TOKEN (new)
    // =========================================================================

    #[tool(
        description = "Get token swaps for a wallet address via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_token_wallet_swaps(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_token_wallet_swaps(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get swaps for a specific token pair via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_token_pair_swaps(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_token_pair_swaps(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get all token categories via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_token_categories(
        &self,
        Parameters(input): Parameters<MoralisChainOnlyInput>,
    ) -> CallToolResult {
        tools::moralis_token_categories(Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get prices for multiple tokens in batch (comma-separated addresses) via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_token_multiple_prices(
        &self,
        Parameters(input): Parameters<MoralisAddressesInput>,
    ) -> CallToolResult {
        tools::moralis_token_multiple_prices(&input.addresses, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get transfers for a token contract (not wallet transfers) via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_token_contract_transfers(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_token_contract_transfers(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get holders summary for a token via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_token_holders_summary(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_token_holders_summary(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get top gainers/traders for a token via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_token_top_gainers(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_token_top_gainers(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    // =========================================================================
    // MORALIS NFT (new)
    // =========================================================================

    #[tool(
        description = "Get NFT collections owned by a wallet via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_nft_wallet_collections(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_nft_wallet_collections(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get NFT transfers by contract address via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_nft_contract_transfers(
        &self,
        Parameters(input): Parameters<MoralisNftContractInput>,
    ) -> CallToolResult {
        tools::moralis_nft_contract_transfers(&input.contract, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get transfers for a specific NFT token via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_nft_token_transfers(
        &self,
        Parameters(input): Parameters<MoralisNftTokenInput>,
    ) -> CallToolResult {
        tools::moralis_nft_token_transfers(
            &input.contract,
            &input.token_id,
            Some(input.chain.as_str()),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get owners of a specific NFT token via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_nft_token_owners(
        &self,
        Parameters(input): Parameters<MoralisNftTokenInput>,
    ) -> CallToolResult {
        tools::moralis_nft_token_owners(
            &input.contract,
            &input.token_id,
            Some(input.chain.as_str()),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get floor price for a specific NFT token via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_nft_token_floor_price(
        &self,
        Parameters(input): Parameters<MoralisNftTokenInput>,
    ) -> CallToolResult {
        tools::moralis_nft_token_floor_price(
            &input.contract,
            &input.token_id,
            Some(input.chain.as_str()),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get trades for a specific NFT token via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_nft_token_trades(
        &self,
        Parameters(input): Parameters<MoralisNftTokenInput>,
    ) -> CallToolResult {
        tools::moralis_nft_token_trades(
            &input.contract,
            &input.token_id,
            Some(input.chain.as_str()),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get NFT trades for a wallet via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_nft_wallet_trades(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_nft_wallet_trades(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get NFT collection traits via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_nft_collection_traits(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_nft_collection_traits(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get NFT collection traits with pagination via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_nft_collection_traits_paginated(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_nft_collection_traits_paginated(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get unique owners count for an NFT collection via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_nft_unique_owners(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_nft_unique_owners(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Resync metadata for a specific NFT token via Moralis. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn moralis_nft_resync_metadata(
        &self,
        Parameters(input): Parameters<MoralisNftTokenInput>,
    ) -> CallToolResult {
        tools::moralis_nft_resync_metadata(
            &input.contract,
            &input.token_id,
            Some(input.chain.as_str()),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get multiple NFTs by token addresses and IDs in batch (format: addr:id,addr:id) via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_nft_multiple_nfts(
        &self,
        Parameters(input): Parameters<MoralisMultipleNftsInput>,
    ) -> CallToolResult {
        tools::moralis_nft_multiple_nfts(&input.tokens, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get historical floor price data for an NFT collection via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_nft_floor_price_historical(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_nft_floor_price_historical(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Sync NFT collection metadata via Moralis. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn moralis_nft_sync_collection(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_nft_sync_collection(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get all NFTs by contract address via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_nft_contract_nfts(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_nft_contract_nfts(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get metadata for multiple NFT contracts in batch (comma-separated addresses) via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_nft_multiple_collections(
        &self,
        Parameters(input): Parameters<MoralisAddressesInput>,
    ) -> CallToolResult {
        tools::moralis_nft_multiple_collections(&input.addresses, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Resync NFT collection traits via Moralis. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn moralis_nft_resync_traits(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_nft_resync_traits(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get NFT sale prices for a collection via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_nft_collection_prices(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_nft_collection_prices(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get NFT sale prices for a specific token via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_nft_token_prices(
        &self,
        Parameters(input): Parameters<MoralisNftTokenInput>,
    ) -> CallToolResult {
        tools::moralis_nft_token_prices(
            &input.contract,
            &input.token_id,
            Some(input.chain.as_str()),
        )
        .await
        .to_response()
    }

    // =========================================================================
    // MORALIS RESOLVE (new)
    // =========================================================================

    #[tool(
        description = "Get all domains for an address via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_resolve_address_domains(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_resolve_address_domains(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get ENS domain details via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_resolve_ens_domain(
        &self,
        Parameters(input): Parameters<MoralisDomainInput>,
    ) -> CallToolResult {
        tools::moralis_resolve_ens_domain(&input.domain, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    // =========================================================================
    // MORALIS TRANSACTION
    // =========================================================================

    #[tool(
        description = "Get transaction details by hash via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_transaction_get(
        &self,
        Parameters(input): Parameters<MoralisTxHashInput>,
    ) -> CallToolResult {
        tools::moralis_transaction_get(&input.tx_hash, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get verbose transaction with decoded data and optional internal transactions via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_transaction_verbose(
        &self,
        Parameters(input): Parameters<MoralisTxVerboseInput>,
    ) -> CallToolResult {
        tools::moralis_transaction_verbose(
            &input.tx_hash,
            input.include_internal,
            Some(input.chain.as_str()),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get transactions for a wallet address via Moralis transaction API",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_transaction_wallet(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_transaction_wallet(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get verbose transactions for a wallet with decoded data and optional internal transactions via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_transaction_wallet_verbose(
        &self,
        Parameters(input): Parameters<MoralisWalletVerboseInput>,
    ) -> CallToolResult {
        tools::moralis_transaction_wallet_verbose(
            &input.address,
            input.include_internal,
            Some(input.chain.as_str()),
        )
        .await
        .to_response()
    }

    // =========================================================================
    // MORALIS BLOCK
    // =========================================================================

    #[tool(
        description = "Get block by number or hash with optional transaction details via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_block_get(
        &self,
        Parameters(input): Parameters<MoralisBlockInput>,
    ) -> CallToolResult {
        tools::moralis_block_get(
            &input.block_number_or_hash,
            input.include_transactions,
            Some(input.chain.as_str()),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get the latest block number for a chain via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_block_latest(
        &self,
        Parameters(input): Parameters<MoralisChainOnlyInput>,
    ) -> CallToolResult {
        tools::moralis_block_latest(Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get block number by date (ISO 8601 format, e.g. 2023-01-01T00:00:00Z) via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_block_date_to_block(
        &self,
        Parameters(input): Parameters<MoralisDateInput>,
    ) -> CallToolResult {
        tools::moralis_block_date_to_block(&input.date, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    // =========================================================================
    // MORALIS DEFI
    // =========================================================================

    #[tool(
        description = "Get price between two tokens in a DEX pair via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_defi_pair_price(
        &self,
        Parameters(input): Parameters<MoralisDefiPairPriceInput>,
    ) -> CallToolResult {
        tools::moralis_defi_pair_price(
            &input.token0,
            &input.token1,
            input.exchange.as_deref(),
            Some(input.chain.as_str()),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get reserves for a DEX pair via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_defi_pair_reserves(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_defi_pair_reserves(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get pair address for two tokens on a DEX via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_defi_pair_address(
        &self,
        Parameters(input): Parameters<MoralisDefiPairAddressInput>,
    ) -> CallToolResult {
        tools::moralis_defi_pair_address(
            &input.token0,
            &input.token1,
            input.exchange.as_deref(),
            Some(input.chain.as_str()),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get DeFi summary for a wallet via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_defi_wallet_summary(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_defi_wallet_summary(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get all DeFi positions for a wallet via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_defi_wallet_positions(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_defi_wallet_positions(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get DeFi positions for a specific protocol via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_defi_protocol_positions(
        &self,
        Parameters(input): Parameters<MoralisProtocolPositionsInput>,
    ) -> CallToolResult {
        tools::moralis_defi_protocol_positions(
            &input.address,
            &input.protocol,
            Some(input.chain.as_str()),
        )
        .await
        .to_response()
    }

    // =========================================================================
    // MORALIS DISCOVERY
    // =========================================================================

    #[tool(
        description = "Get token analytics (buyers, sellers, volume) for a specific token via Moralis discovery",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_discovery_token_analytics(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_discovery_token_analytics(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get token score (security, verification, spam status) via Moralis discovery",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_discovery_token_score(
        &self,
        Parameters(input): Parameters<MoralisAddressInput>,
    ) -> CallToolResult {
        tools::moralis_discovery_token_score(&input.address, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get a token's score history via Moralis discovery (EVM only)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_discovery_token_score_history(
        &self,
        Parameters(input): Parameters<MoralisTokenScoreHistoryInput>,
    ) -> CallToolResult {
        tools::moralis_discovery_token_score_history(
            &input.address,
            input.timeframe.as_deref(),
            Some(input.chain.as_str()),
        )
        .await
        .to_response()
    }

    // =========================================================================
    // MORALIS ANALYTICS
    // =========================================================================

    #[tool(
        description = "Get token analytics timeseries data (comma-separated addresses, optional timeframe) via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_analytics_timeseries(
        &self,
        Parameters(input): Parameters<MoralisAnalyticsTimeseriesInput>,
    ) -> CallToolResult {
        tools::moralis_analytics_timeseries(
            &input.addresses,
            input.timeframe.as_deref(),
            Some(input.chain.as_str()),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get batch token analytics for multiple tokens (comma-separated addresses) via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_analytics_batch(
        &self,
        Parameters(input): Parameters<MoralisAddressesInput>,
    ) -> CallToolResult {
        tools::moralis_analytics_batch(&input.addresses, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    // =========================================================================
    // MORALIS ENTITIES
    // =========================================================================

    #[tool(
        description = "Search for entities (wallets, protocols, exchanges) via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_entities_search(
        &self,
        Parameters(input): Parameters<MoralisSearchInput>,
    ) -> CallToolResult {
        tools::moralis_entities_search(&input.query, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get entity details by ID via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_entities_get(
        &self,
        Parameters(input): Parameters<MoralisEntityIdInput>,
    ) -> CallToolResult {
        tools::moralis_entities_get(&input.entity_id, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get all entity categories via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_entities_categories(
        &self,
        Parameters(input): Parameters<MoralisChainOnlyInput>,
    ) -> CallToolResult {
        tools::moralis_entities_categories(Some(input.chain.as_str()))
            .await
            .to_response()
    }

    #[tool(
        description = "Get entities in a specific category via Moralis",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn moralis_entities_category_entities(
        &self,
        Parameters(input): Parameters<MoralisCategoryIdInput>,
    ) -> CallToolResult {
        tools::moralis_entities_category_entities(&input.category_id, Some(input.chain.as_str()))
            .await
            .to_response()
    }

    // =========================================================================
    // DUNE
    // =========================================================================

    #[tool(
        description = "Execute a Dune Analytics query",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn dune_query(&self, Parameters(input): Parameters<DuneQueryInput>) -> CallToolResult {
        tools::dune_query(&input.query_id, input.params.as_deref())
            .await
            .to_response()
    }

    #[tool(
        description = "Execute SQL directly on Dune",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn dune_sql(&self, Parameters(input): Parameters<DuneSqlInput>) -> CallToolResult {
        tools::dune_sql(&input.sql).await.to_response()
    }

    #[tool(
        description = "Get Dune query execution results",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn dune_execution(
        &self,
        Parameters(input): Parameters<DuneExecutionInput>,
    ) -> CallToolResult {
        tools::dune_execution(&input.execution_id)
            .await
            .to_response()
    }

    // --- Dune Queries CRUD ---

    #[tool(
        description = "Create a saved Dune Analytics query. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    async fn dune_queries_create(
        &self,
        Parameters(input): Parameters<DuneQueriesCreateInput>,
    ) -> CallToolResult {
        tools::dune_queries_create(
            &input.name,
            &input.sql,
            input.description.as_deref(),
            input.private,
            input.tags.as_deref(),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get details of a saved Dune query",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn dune_queries_get(
        &self,
        Parameters(input): Parameters<DuneQueriesGetInput>,
    ) -> CallToolResult {
        tools::dune_queries_get(&input.query_id).await.to_response()
    }

    #[tool(
        description = "Update an existing Dune query. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn dune_queries_update(
        &self,
        Parameters(input): Parameters<DuneQueriesUpdateInput>,
    ) -> CallToolResult {
        tools::dune_queries_update(
            &input.query_id,
            input.name.as_deref(),
            input.sql.as_deref(),
            input.description.as_deref(),
            input.tags.as_deref(),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "List all saved Dune queries",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn dune_queries_list(
        &self,
        Parameters(input): Parameters<DuneQueriesListInput>,
    ) -> CallToolResult {
        tools::dune_queries_list(input.limit, input.offset)
            .await
            .to_response()
    }

    #[tool(
        description = "Archive a Dune query. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn dune_queries_archive(
        &self,
        Parameters(input): Parameters<DuneQueriesIdInput>,
    ) -> CallToolResult {
        tools::dune_queries_archive(&input.query_id)
            .await
            .to_response()
    }

    #[tool(
        description = "Unarchive a Dune query. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn dune_queries_unarchive(
        &self,
        Parameters(input): Parameters<DuneQueriesIdInput>,
    ) -> CallToolResult {
        tools::dune_queries_unarchive(&input.query_id)
            .await
            .to_response()
    }

    #[tool(
        description = "Make a Dune query private. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn dune_queries_make_private(
        &self,
        Parameters(input): Parameters<DuneQueriesIdInput>,
    ) -> CallToolResult {
        tools::dune_queries_make_private(&input.query_id)
            .await
            .to_response()
    }

    #[tool(
        description = "Make a Dune query public. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn dune_queries_make_public(
        &self,
        Parameters(input): Parameters<DuneQueriesIdInput>,
    ) -> CallToolResult {
        tools::dune_queries_make_public(&input.query_id)
            .await
            .to_response()
    }

    // --- Dune Tables CRUD ---

    #[tool(
        description = "Create a Dune table with a JSON schema definition. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    async fn dune_tables_create(
        &self,
        Parameters(input): Parameters<DuneTablesCreateInput>,
    ) -> CallToolResult {
        tools::dune_tables_create(
            &input.namespace,
            &input.table_name,
            &input.schema_json,
            input.description.as_deref(),
            input.private,
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Upload CSV data to a Dune table. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    async fn dune_tables_upload_csv(
        &self,
        Parameters(input): Parameters<DuneTablesUploadCsvInput>,
    ) -> CallToolResult {
        tools::dune_tables_upload_csv(
            &input.table_name,
            &input.data,
            input.description.as_deref(),
            input.private,
        )
        .await
        .to_response()
    }

    #[tool(
        description = "List Dune tables",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn dune_tables_list(
        &self,
        Parameters(input): Parameters<DuneTablesListInput>,
    ) -> CallToolResult {
        tools::dune_tables_list(input.limit, input.offset)
            .await
            .to_response()
    }

    #[tool(
        description = "Get details of a Dune table",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn dune_tables_get(
        &self,
        Parameters(input): Parameters<DuneTablesGetInput>,
    ) -> CallToolResult {
        tools::dune_tables_get(&input.namespace, &input.table_name)
            .await
            .to_response()
    }

    #[tool(
        description = "Insert rows into a Dune table. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    async fn dune_tables_insert(
        &self,
        Parameters(input): Parameters<DuneTablesInsertInput>,
    ) -> CallToolResult {
        tools::dune_tables_insert(&input.namespace, &input.table_name, &input.data_json)
            .await
            .to_response()
    }

    #[tool(
        description = "Clear all data from a Dune table. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn dune_tables_clear(
        &self,
        Parameters(input): Parameters<DuneTablesNamespaceTableInput>,
    ) -> CallToolResult {
        tools::dune_tables_clear(&input.namespace, &input.table_name)
            .await
            .to_response()
    }

    #[tool(
        description = "Delete a Dune table. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn dune_tables_delete(
        &self,
        Parameters(input): Parameters<DuneTablesNamespaceTableInput>,
    ) -> CallToolResult {
        tools::dune_tables_delete(&input.namespace, &input.table_name)
            .await
            .to_response()
    }

    // --- Dune Materialized Views ---

    #[tool(
        description = "Create or update a Dune materialized view. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn dune_matviews_upsert(
        &self,
        Parameters(input): Parameters<DuneMatviewsUpsertInput>,
    ) -> CallToolResult {
        tools::dune_matviews_upsert(
            &input.name,
            &input.query_id,
            input.cron.as_deref(),
            input.expires_at.as_deref(),
            input.private,
            input.performance.as_deref(),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get details of a Dune materialized view",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn dune_matviews_get(
        &self,
        Parameters(input): Parameters<DuneMatviewsNameInput>,
    ) -> CallToolResult {
        tools::dune_matviews_get(&input.name).await.to_response()
    }

    #[tool(
        description = "List Dune materialized views",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn dune_matviews_list(
        &self,
        Parameters(input): Parameters<DuneMatviewsListInput>,
    ) -> CallToolResult {
        tools::dune_matviews_list(input.limit, input.offset)
            .await
            .to_response()
    }

    #[tool(
        description = "Refresh a Dune materialized view. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    async fn dune_matviews_refresh(
        &self,
        Parameters(input): Parameters<DuneMatviewsRefreshInput>,
    ) -> CallToolResult {
        tools::dune_matviews_refresh(&input.name, input.performance.as_deref())
            .await
            .to_response()
    }

    #[tool(
        description = "Delete a Dune materialized view. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn dune_matviews_delete(
        &self,
        Parameters(input): Parameters<DuneMatviewsNameInput>,
    ) -> CallToolResult {
        tools::dune_matviews_delete(&input.name).await.to_response()
    }

    // --- Dune Pipelines ---

    #[tool(
        description = "Execute a Dune pipeline. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    async fn dune_pipelines_execute(
        &self,
        Parameters(input): Parameters<DunePipelinesExecuteInput>,
    ) -> CallToolResult {
        tools::dune_pipelines_execute(
            &input.pipeline_json,
            input.params.as_deref(),
            input.performance.as_deref(),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get Dune pipeline execution status",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn dune_pipelines_status(
        &self,
        Parameters(input): Parameters<DunePipelinesStatusInput>,
    ) -> CallToolResult {
        tools::dune_pipelines_status(&input.execution_id)
            .await
            .to_response()
    }

    // --- Dune Usage ---

    #[tool(
        description = "Get Dune Analytics usage and billing information",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn dune_usage(&self) -> CallToolResult {
        tools::dune_usage().await.to_response()
    }

    // =========================================================================
    // CURVE (additional)
    // =========================================================================

    #[tool(
        description = "Get Curve pool volumes",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn curve_volumes(
        &self,
        Parameters(input): Parameters<CurvePoolsInput>,
    ) -> CallToolResult {
        tools::curve_volumes(Some(&input.chain)).await.to_response()
    }

    #[tool(
        description = "Get Curve lending vaults on a chain",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn curve_lending(
        &self,
        Parameters(input): Parameters<CurvePoolsInput>,
    ) -> CallToolResult {
        tools::curve_lending(&input.chain).await.to_response()
    }

    #[tool(
        description = "Get Curve token list",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn curve_tokens(&self, Parameters(input): Parameters<CurvePoolsInput>) -> CallToolResult {
        tools::curve_tokens(Some(&input.chain)).await.to_response()
    }

    #[tool(
        description = "Get crvUSD market data",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn curve_crvusd(&self) -> CallToolResult {
        tools::curve_crvusd().await.to_response()
    }

    #[tool(
        description = "Get Curve token prices",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn curve_prices(&self, Parameters(input): Parameters<CurvePoolsInput>) -> CallToolResult {
        tools::curve_prices(Some(&input.chain)).await.to_response()
    }

    #[tool(
        description = "Get Curve pool OHLC data: price of reference_token denominated in main_token (both pool coins). Defaults to the last 7 days.",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn curve_ohlc(
        &self,
        Parameters(input): Parameters<CurvePoolPairInput>,
    ) -> CallToolResult {
        tools::curve_ohlc(
            &input.chain,
            &input.address,
            &input.main_token,
            &input.reference_token,
            input.start,
            input.end,
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get Curve pool trades between two pool coins (main_token, reference_token)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn curve_trades(
        &self,
        Parameters(input): Parameters<CurveTradesInput>,
    ) -> CallToolResult {
        tools::curve_trades(
            &input.chain,
            &input.address,
            &input.main_token,
            &input.reference_token,
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get Curve DAO data",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn curve_dao(&self) -> CallToolResult {
        tools::curve_dao().await.to_response()
    }

    // --- Router additional ---

    #[tool(
        description = "Get calldata for a Curve swap (encode route into transaction data)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn curve_router_encode(
        &self,
        Parameters(input): Parameters<CurveRouterEncodeInput>,
    ) -> CallToolResult {
        tools::curve_router_encode(
            &input.from,
            &input.to,
            &input.amount,
            &input.min_out,
            Some(&input.chain),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get Curve router graph statistics (token count, edge count)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn curve_router_stats(
        &self,
        Parameters(input): Parameters<CurvePoolsInput>,
    ) -> CallToolResult {
        tools::curve_router_stats(Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "Get Curve router contract address for a chain",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn curve_router_address(
        &self,
        Parameters(input): Parameters<CurvePoolsInput>,
    ) -> CallToolResult {
        tools::curve_router_address(Some(&input.chain))
            .await
            .to_response()
    }

    // --- Pools additional ---

    #[tool(
        description = "Get Curve pools from a specific registry on a chain",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn curve_pools_registry(
        &self,
        Parameters(input): Parameters<CurveChainRegistryInput>,
    ) -> CallToolResult {
        tools::curve_pools_registry(&input.chain, &input.registry)
            .await
            .to_response()
    }

    #[tool(
        description = "Get all Curve pools across all chains",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn curve_pools_all(&self) -> CallToolResult {
        tools::curve_pools_all().await.to_response()
    }

    #[tool(
        description = "Get Curve pools with TVL >= $10k (optionally filtered by chain)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn curve_pools_big(
        &self,
        Parameters(input): Parameters<CurveOptionalChainInput>,
    ) -> CallToolResult {
        tools::curve_pools_big(input.chain.as_deref())
            .await
            .to_response()
    }

    #[tool(
        description = "Get Curve pools with TVL < $10k (optionally filtered by chain)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn curve_pools_small(
        &self,
        Parameters(input): Parameters<CurveOptionalChainInput>,
    ) -> CallToolResult {
        tools::curve_pools_small(input.chain.as_deref())
            .await
            .to_response()
    }

    #[tool(
        description = "Get Curve pools with $0 TVL (optionally filtered by chain)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn curve_pools_empty(
        &self,
        Parameters(input): Parameters<CurveOptionalChainInput>,
    ) -> CallToolResult {
        tools::curve_pools_empty(input.chain.as_deref())
            .await
            .to_response()
    }

    #[tool(
        description = "Get Curve pool addresses on a chain",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn curve_pools_addresses(
        &self,
        Parameters(input): Parameters<CurvePoolsInput>,
    ) -> CallToolResult {
        tools::curve_pools_addresses(Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "Get hidden/dysfunctional Curve pools",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn curve_pools_hidden(&self) -> CallToolResult {
        tools::curve_pools_hidden().await.to_response()
    }

    // --- Volumes additional ---

    #[tool(
        description = "Get all Curve gauge data",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn curve_volumes_gauges(&self) -> CallToolResult {
        tools::curve_volumes_gauges().await.to_response()
    }

    #[tool(
        description = "Get total 24h Curve volume for a chain",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn curve_volumes_total(
        &self,
        Parameters(input): Parameters<CurvePoolsInput>,
    ) -> CallToolResult {
        tools::curve_volumes_total(Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "Get Curve base APYs for pools on a chain",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn curve_volumes_apys(
        &self,
        Parameters(input): Parameters<CurvePoolsInput>,
    ) -> CallToolResult {
        tools::curve_volumes_apys(Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "Get crvUSD AMM volumes",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn curve_volumes_crvusd(&self) -> CallToolResult {
        tools::curve_volumes_crvusd().await.to_response()
    }

    // --- Lending additional ---

    #[tool(
        description = "Get all Curve lending vaults across all chains",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn curve_lending_all(&self) -> CallToolResult {
        tools::curve_lending_all().await.to_response()
    }

    #[tool(
        description = "Get Curve lending vaults from a specific registry on a chain",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn curve_lending_registry(
        &self,
        Parameters(input): Parameters<CurveChainRegistryInput>,
    ) -> CallToolResult {
        tools::curve_lending_registry(&input.chain, &input.registry)
            .await
            .to_response()
    }

    // --- CrvUSD additional ---

    #[tool(
        description = "Get CRV (not crvUSD) circulating supply. For crvUSD supply use curve_crvusd.",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn curve_crv_circulating_supply(&self) -> CallToolResult {
        tools::curve_crv_circulating_supply().await.to_response()
    }

    #[tool(
        description = "Get scrvUSD total supply",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn curve_crvusd_scrvusd_supply(&self) -> CallToolResult {
        tools::curve_crvusd_scrvusd_supply().await.to_response()
    }

    #[tool(
        description = "Get crvUSD markets (optionally filtered by chain)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn curve_crvusd_markets(
        &self,
        Parameters(input): Parameters<CurveOptionalChainInput>,
    ) -> CallToolResult {
        tools::curve_crvusd_markets(input.chain.as_deref())
            .await
            .to_response()
    }

    #[tool(
        description = "Get crvUSD savings stats",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn curve_crvusd_savings(&self) -> CallToolResult {
        tools::curve_crvusd_savings().await.to_response()
    }

    // --- Prices additional ---

    #[tool(
        description = "Get Curve supported chains for prices",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn curve_prices_chains(&self) -> CallToolResult {
        tools::curve_prices_chains().await.to_response()
    }

    #[tool(
        description = "Get Curve chain stats",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn curve_prices_chain_stats(&self) -> CallToolResult {
        tools::curve_prices_chain_stats().await.to_response()
    }

    #[tool(
        description = "Get USD price for a specific token on Curve",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn curve_prices_token(
        &self,
        Parameters(input): Parameters<CurveChainAddressInput>,
    ) -> CallToolResult {
        tools::curve_prices_token(&input.chain, &input.address)
            .await
            .to_response()
    }

    #[tool(
        description = "Get price history for a token on Curve. Requires start and end timestamps.",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn curve_prices_history(
        &self,
        Parameters(input): Parameters<CurveChainAddressTimeRangeInput>,
    ) -> CallToolResult {
        tools::curve_prices_history(&input.chain, &input.address, input.start, input.end)
            .await
            .to_response()
    }

    #[tool(
        description = "Get USD volume for a chain from the Curve Prices API (default: last 30 days, daily)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn curve_prices_volume(
        &self,
        Parameters(input): Parameters<CurveChainVolumeInput>,
    ) -> CallToolResult {
        tools::curve_prices_volume(
            &input.chain,
            input.start,
            input.end,
            input.interval.as_deref(),
        )
        .await
        .to_response()
    }

    // --- OHLC additional ---

    #[tool(
        description = "Get LP token OHLC data on Curve (address is the pool address). start/end default to the last 7 days.",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn curve_ohlc_lp_token(
        &self,
        Parameters(input): Parameters<CurveChainAddressTimeRangeInput>,
    ) -> CallToolResult {
        tools::curve_ohlc_lp_token(&input.chain, &input.address, input.start, input.end)
            .await
            .to_response()
    }

    // --- DAO additional ---

    #[tool(
        description = "Get Curve DAO proposals",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn curve_dao_proposals(&self) -> CallToolResult {
        tools::curve_dao_proposals().await.to_response()
    }

    #[tool(
        description = "Get top CRV lockers",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn curve_dao_lockers(
        &self,
        Parameters(input): Parameters<CurveDaoLockersInput>,
    ) -> CallToolResult {
        tools::curve_dao_lockers(input.top).await.to_response()
    }

    // =========================================================================
    // QUOTE (additional)
    // =========================================================================

    #[tool(
        description = "Get quote from a specific aggregator (openocean, kyberswap, 0x, 1inch, cowswap, lifi, velora, velora-delta, enso, propamm)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn quote_from(&self, Parameters(input): Parameters<QuoteFromInput>) -> CallToolResult {
        tools::quote_from(
            &input.source,
            &input.from_token,
            &input.to_token,
            &input.amount,
            Some(&input.chain),
            input.decimals,
            input.sender.as_deref(),
            input.slippage,
            input.show_tx,
        )
        .await
        .to_response()
    }

    // =========================================================================
    // CHAINLINK (additional)
    // =========================================================================

    #[tool(
        description = "List available Chainlink Data Streams feeds",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn chainlink_streams_feeds(&self) -> CallToolResult {
        tools::chainlink_streams_feeds().await.to_response()
    }

    #[tool(
        description = "Get latest report for a Chainlink Data Streams feed",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn chainlink_streams_latest(
        &self,
        Parameters(input): Parameters<ChainlinkStreamsFeedInput>,
    ) -> CallToolResult {
        tools::chainlink_streams_latest(&input.feed_id)
            .await
            .to_response()
    }

    #[tool(
        description = "Get Chainlink Data Streams report at a specific timestamp",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn chainlink_streams_report(
        &self,
        Parameters(input): Parameters<ChainlinkStreamsReportInput>,
    ) -> CallToolResult {
        tools::chainlink_streams_report(&input.feed_id, input.timestamp)
            .await
            .to_response()
    }

    #[tool(
        description = "Get bulk Chainlink Data Streams reports for multiple feeds at a timestamp",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn chainlink_streams_bulk(
        &self,
        Parameters(input): Parameters<ChainlinkStreamsBulkInput>,
    ) -> CallToolResult {
        tools::chainlink_streams_bulk(&input.feed_ids, input.timestamp)
            .await
            .to_response()
    }

    #[tool(
        description = "Get paginated Chainlink Data Streams report history for a feed",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn chainlink_streams_history(
        &self,
        Parameters(input): Parameters<ChainlinkStreamsHistoryInput>,
    ) -> CallToolResult {
        tools::chainlink_streams_history(&input.feed_id, input.timestamp, input.limit)
            .await
            .to_response()
    }

    // =========================================================================
    // CEX (additional)
    // =========================================================================

    #[tool(
        description = "Get all tickers from an exchange",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn cex_tickers(&self, Parameters(input): Parameters<CexExchangeInput>) -> CallToolResult {
        tools::cex_tickers(&input.exchange, None)
            .await
            .to_response()
    }

    #[tool(
        description = "Get OHLCV candlestick data from an exchange",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn cex_ohlcv(&self, Parameters(input): Parameters<CexOhlcvInput>) -> CallToolResult {
        tools::cex_ohlcv(&input.exchange, &input.symbol, input.timeframe.as_deref())
            .await
            .to_response()
    }

    #[tool(
        description = "Get recent trades from an exchange",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn cex_trades(&self, Parameters(input): Parameters<CexTradesInput>) -> CallToolResult {
        tools::cex_trades(&input.exchange, &input.symbol)
            .await
            .to_response()
    }

    #[tool(
        description = "Get market info from an exchange",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn cex_markets(&self, Parameters(input): Parameters<CexExchangeInput>) -> CallToolResult {
        tools::cex_markets(&input.exchange).await.to_response()
    }

    #[tool(
        description = "Compare prices across exchanges",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn cex_compare(&self, Parameters(input): Parameters<CexCompareInput>) -> CallToolResult {
        tools::cex_compare(&input.symbol).await.to_response()
    }

    // =========================================================================
    // UNISWAP (additional)
    // =========================================================================

    #[tool(
        description = "Get Uniswap pool liquidity data",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn uniswap_liquidity(
        &self,
        Parameters(input): Parameters<UniswapPoolAddressInput>,
    ) -> CallToolResult {
        tools::uniswap_liquidity(&input.pool, Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "Get recent swaps for a Uniswap pool from the subgraph (Ethereum mainnet only)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn uniswap_swaps(
        &self,
        Parameters(input): Parameters<UniswapSubgraphPoolInput>,
    ) -> CallToolResult {
        tools::uniswap_swaps(&input.pool, input.version.as_deref())
            .await
            .to_response()
    }

    #[tool(
        description = "Get Uniswap pool daily data from the subgraph (Ethereum mainnet only)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn uniswap_day_data(
        &self,
        Parameters(input): Parameters<UniswapSubgraphPoolInput>,
    ) -> CallToolResult {
        tools::uniswap_day_data(&input.pool, input.version.as_deref())
            .await
            .to_response()
    }

    #[tool(
        description = "Get token balance from Uniswap",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn uniswap_balance(
        &self,
        Parameters(input): Parameters<UniswapBalanceInput>,
    ) -> CallToolResult {
        tools::uniswap_balance(&input.token, &input.address, Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "Get well-known Uniswap factory, pool and token addresses (Ethereum mainnet)",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn uniswap_addresses(
        &self,
        Parameters(input): Parameters<UniswapEthPriceInput>,
    ) -> CallToolResult {
        tools::uniswap_addresses(input.version.as_deref())
            .await
            .to_response()
    }

    // =========================================================================
    // KONG (Yearn)
    // =========================================================================

    #[tool(
        description = "Get Yearn vaults via Kong",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn kong_vaults(&self, Parameters(input): Parameters<KongChainInput>) -> CallToolResult {
        tools::kong_vaults(Some(&input.chain_id))
            .await
            .to_response()
    }

    #[tool(
        description = "List all strategies via Kong",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn kong_strategies(
        &self,
        Parameters(input): Parameters<KongChainInput>,
    ) -> CallToolResult {
        tools::kong_strategies(Some(&input.chain_id))
            .await
            .to_response()
    }

    #[tool(
        description = "Get token prices via Kong",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn kong_prices(&self, Parameters(input): Parameters<KongPricesInput>) -> CallToolResult {
        tools::kong_prices(&input.address, Some(&input.chain_id))
            .await
            .to_response()
    }

    #[tool(
        description = "Get Yearn TVL via Kong",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn kong_tvl(&self, Parameters(input): Parameters<KongTvlInput>) -> CallToolResult {
        tools::kong_tvl(&input.address, Some(&input.chain_id))
            .await
            .to_response()
    }

    #[tool(
        description = "Get vault reports via Kong",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn kong_reports(
        &self,
        Parameters(input): Parameters<KongReportsInput>,
    ) -> CallToolResult {
        tools::kong_reports(&input.report_type, &input.address, Some(&input.chain_id))
            .await
            .to_response()
    }

    // =========================================================================
    // 1INCH (additional)
    // =========================================================================

    #[tool(
        description = "Get swap calldata from 1inch",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn oneinch_swap(
        &self,
        Parameters(input): Parameters<OneinchSwapInput>,
    ) -> CallToolResult {
        tools::oneinch_swap(
            &input.src,
            &input.dst,
            &input.amount,
            &input.from,
            input.chain_id,
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get supported tokens from 1inch",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn oneinch_tokens(
        &self,
        Parameters(input): Parameters<OneinchChainInput>,
    ) -> CallToolResult {
        tools::oneinch_tokens(input.chain_id).await.to_response()
    }

    #[tool(
        description = "Get liquidity sources from 1inch",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn oneinch_sources(
        &self,
        Parameters(input): Parameters<OneinchChainInput>,
    ) -> CallToolResult {
        tools::oneinch_sources(input.chain_id).await.to_response()
    }

    #[tool(
        description = "Get spender address from 1inch",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn oneinch_spender(
        &self,
        Parameters(input): Parameters<OneinchChainInput>,
    ) -> CallToolResult {
        tools::oneinch_spender(input.chain_id).await.to_response()
    }

    #[tool(
        description = "Check token allowance for 1inch",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn oneinch_allowance(
        &self,
        Parameters(input): Parameters<OneinchAllowanceInput>,
    ) -> CallToolResult {
        tools::oneinch_allowance(&input.token, &input.owner, input.chain_id)
            .await
            .to_response()
    }

    #[tool(
        description = "Get approve calldata for 1inch",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn oneinch_approve(
        &self,
        Parameters(input): Parameters<OneinchApproveInput>,
    ) -> CallToolResult {
        tools::oneinch_approve(&input.token, input.amount.as_deref(), input.chain_id)
            .await
            .to_response()
    }

    // =========================================================================
    // OPENOCEAN (additional)
    // =========================================================================

    #[tool(
        description = "Get swap calldata from De¹ (formerly OpenOcean)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn openocean_swap(
        &self,
        Parameters(input): Parameters<OpenoceanSwapInput>,
    ) -> CallToolResult {
        tools::openocean_swap(
            &input.in_token,
            &input.out_token,
            &input.amount,
            &input.account,
            Some(&input.chain),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get reverse quote from De¹ (formerly OpenOcean)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn openocean_reverse_quote(
        &self,
        Parameters(input): Parameters<OpenoceanReverseQuoteInput>,
    ) -> CallToolResult {
        tools::openocean_reverse_quote(
            &input.in_token,
            &input.out_token,
            &input.amount,
            Some(&input.chain),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get supported tokens from De¹ (formerly OpenOcean)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn openocean_tokens(
        &self,
        Parameters(input): Parameters<OpenoceanChainInput>,
    ) -> CallToolResult {
        tools::openocean_tokens(Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "Get supported DEXes from De¹ (formerly OpenOcean)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn openocean_dexes(
        &self,
        Parameters(input): Parameters<OpenoceanChainInput>,
    ) -> CallToolResult {
        tools::openocean_dexes(Some(&input.chain))
            .await
            .to_response()
    }

    // =========================================================================
    // KYBERSWAP
    // =========================================================================

    #[tool(
        description = "Get swap routes from KyberSwap",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn kyberswap_routes(
        &self,
        Parameters(input): Parameters<KyberRoutesInput>,
    ) -> CallToolResult {
        tools::kyberswap_routes(
            &input.token_in,
            &input.token_out,
            &input.amount_in,
            Some(&input.chain),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get route data from KyberSwap",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn kyberswap_route_data(
        &self,
        Parameters(input): Parameters<KyberRoutesInput>,
    ) -> CallToolResult {
        tools::kyberswap_route_data(
            &input.token_in,
            &input.token_out,
            &input.amount_in,
            Some(&input.chain),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Build swap transaction from KyberSwap",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn kyberswap_build(
        &self,
        Parameters(input): Parameters<KyberBuildInput>,
    ) -> CallToolResult {
        tools::kyberswap_build(
            &input.token_in,
            &input.token_out,
            &input.amount_in,
            &input.sender,
            &input.recipient,
            &input.route_summary,
            Some(&input.chain),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get KyberSwap route and swap calldata in one call (partner-only endpoint: needs client_id or KYBERSWAP_CLIENT_ID). Returns calldata only; nothing is sent",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn kyberswap_swap(
        &self,
        Parameters(input): Parameters<KyberSwapInput>,
    ) -> CallToolResult {
        tools::kyberswap_swap(
            &input.token_in,
            &input.token_out,
            &input.amount_in,
            &input.sender,
            input.recipient.as_deref(),
            input.slippage_bps,
            input.exclude_rfq,
            input.client_id.as_deref(),
            Some(&input.chain),
        )
        .await
        .to_response()
    }

    // =========================================================================
    // 0X (additional)
    // =========================================================================

    #[tool(
        description = "Get price indicative quote from 0x",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn zerox_price(&self, Parameters(input): Parameters<ZeroxPriceInput>) -> CallToolResult {
        tools::zerox_price(
            &input.sell_token,
            &input.buy_token,
            &input.sell_amount,
            &input.taker,
            input.allowance_holder,
            Some(&input.chain),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get liquidity sources from 0x",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn zerox_sources(
        &self,
        Parameters(input): Parameters<ZeroxChainInput>,
    ) -> CallToolResult {
        tools::zerox_sources(Some(&input.chain)).await.to_response()
    }

    #[tool(
        description = "Get chains supported by the 0x Swap API (or the Gasless API with gasless=true)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn zerox_chains(
        &self,
        Parameters(input): Parameters<ZeroxChainsInput>,
    ) -> CallToolResult {
        tools::zerox_chains(input.gasless).await.to_response()
    }

    #[tool(
        description = "Get indicative price for a gasless swap from 0x (ERC-20 sell token; gas paid from the sell token)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn zerox_gasless_price(
        &self,
        Parameters(input): Parameters<ZeroxGaslessInput>,
    ) -> CallToolResult {
        tools::zerox_gasless_price(
            &input.sell_token,
            &input.buy_token,
            &input.sell_amount,
            &input.taker,
            input.slippage_bps,
            Some(&input.chain),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get firm gasless quote from 0x: the EIP-712 trade (and approval, if needed) to sign. Does not submit anything",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn zerox_gasless_quote(
        &self,
        Parameters(input): Parameters<ZeroxGaslessInput>,
    ) -> CallToolResult {
        tools::zerox_gasless_quote(
            &input.sell_token,
            &input.buy_token,
            &input.sell_amount,
            &input.taker,
            input.slippage_bps,
            Some(&input.chain),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get status of a submitted 0x gasless trade",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn zerox_gasless_status(
        &self,
        Parameters(input): Parameters<ZeroxGaslessStatusInput>,
    ) -> CallToolResult {
        tools::zerox_gasless_status(&input.trade_hash, Some(&input.chain))
            .await
            .to_response()
    }

    // =========================================================================
    // COWSWAP (additional)
    // =========================================================================

    #[tool(
        description = "Get order details from CoW Swap",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn cowswap_order(
        &self,
        Parameters(input): Parameters<CowswapOrderInput>,
    ) -> CallToolResult {
        tools::cowswap_order(&input.order_uid, Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "Get orders for an address from CoW Swap (paginated, optional offset and limit)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn cowswap_orders(
        &self,
        Parameters(input): Parameters<CowswapOrdersInput>,
    ) -> CallToolResult {
        tools::cowswap_orders(&input.owner, input.offset, input.limit, Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "Get trades for an address from CoW Swap (paginated, newest first)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn cowswap_trades(
        &self,
        Parameters(input): Parameters<CowswapTradesInput>,
    ) -> CallToolResult {
        tools::cowswap_trades(&input.owner, input.offset, input.limit, Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "Get trades for an order from CoW Swap (paginated, newest first)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn cowswap_order_trades(
        &self,
        Parameters(input): Parameters<CowswapOrderTradesInput>,
    ) -> CallToolResult {
        tools::cowswap_order_trades(
            &input.order_uid,
            input.offset,
            input.limit,
            Some(&input.chain),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get current auction from CoW Swap",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn cowswap_auction(
        &self,
        Parameters(input): Parameters<CowswapChainInput>,
    ) -> CallToolResult {
        tools::cowswap_auction(Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "Get solver competition data from CoW Swap by auction ID, settlement tx hash, or latest",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn cowswap_competition(
        &self,
        Parameters(input): Parameters<CowswapAuctionInput>,
    ) -> CallToolResult {
        tools::cowswap_competition(
            input.auction_id.as_deref(),
            input.tx_hash.as_deref(),
            Some(&input.chain),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get native token price from CoW Swap",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn cowswap_native_price(
        &self,
        Parameters(input): Parameters<CowswapTokenInput>,
    ) -> CallToolResult {
        tools::cowswap_native_price(&input.token, Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "Get competition status of an order from CoW Swap (status and solver bids)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn cowswap_order_status(
        &self,
        Parameters(input): Parameters<CowswapOrderInput>,
    ) -> CallToolResult {
        tools::cowswap_order_status(&input.order_uid, Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "Get the orders settled in a transaction from CoW Swap",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn cowswap_orders_by_tx(
        &self,
        Parameters(input): Parameters<CowswapTxHashInput>,
    ) -> CallToolResult {
        tools::cowswap_orders_by_tx(&input.tx_hash, Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "Get several orders by UID from CoW Swap (up to 128; unknown UIDs are left out)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn cowswap_orders_by_uids(
        &self,
        Parameters(input): Parameters<CowswapOrdersByUidsInput>,
    ) -> CallToolResult {
        tools::cowswap_orders_by_uids(&input.uids, Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "Get the full appData document registered for an appData hash from CoW Swap",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn cowswap_app_data(
        &self,
        Parameters(input): Parameters<CowswapAppDataInput>,
    ) -> CallToolResult {
        tools::cowswap_app_data(&input.app_data_hash, Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "Get the total surplus a user has earned on CoW Swap (endpoint marked unstable by CoW)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn cowswap_surplus(
        &self,
        Parameters(input): Parameters<CowswapAddressInput>,
    ) -> CallToolResult {
        tools::cowswap_surplus(&input.address, Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "Create a new order on CoW Swap (MEV-protected). Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    async fn cowswap_create_order(
        &self,
        Parameters(input): Parameters<CowswapCreateOrderInput>,
    ) -> CallToolResult {
        tools::cowswap_create_order(
            &input.sell_token,
            &input.buy_token,
            &input.sell_amount,
            &input.buy_amount,
            input.valid_to,
            &input.from,
            &input.receiver,
            &input.signature,
            &input.kind,
            &input.signing_scheme,
            input.fee_amount.as_deref(),
            input.app_data.as_deref(),
            input.partially_fillable,
            input.quote_id,
            Some(&input.chain),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Cancel a single CoW Swap order (deprecated upstream API; prefer cowswap_cancel_orders). Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn cowswap_cancel_order(
        &self,
        Parameters(input): Parameters<CowswapCancelOrderInput>,
    ) -> CallToolResult {
        tools::cowswap_cancel_order(&input.uid, &input.signature, Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "Cancel one or more CoW Swap orders (up to 128) with a signed OrderCancellations payload. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn cowswap_cancel_orders(
        &self,
        Parameters(input): Parameters<CowswapCancelOrdersInput>,
    ) -> CallToolResult {
        tools::cowswap_cancel_orders(
            &input.uids,
            &input.signature,
            input.signing_scheme.as_deref(),
            Some(&input.chain),
        )
        .await
        .to_response()
    }

    // =========================================================================
    // LIFI (additional)
    // =========================================================================

    #[tool(
        description = "Get multiple routes from LI.FI",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn lifi_routes(&self, Parameters(input): Parameters<LifiQuoteInput>) -> CallToolResult {
        tools::lifi_routes(
            input.from_chain,
            &input.from_token,
            input.to_chain,
            &input.to_token,
            &input.amount,
            &input.from_address,
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get best route from LI.FI",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn lifi_best_route(
        &self,
        Parameters(input): Parameters<LifiQuoteInput>,
    ) -> CallToolResult {
        tools::lifi_best_route(
            input.from_chain,
            &input.from_token,
            input.to_chain,
            &input.to_token,
            &input.amount,
            &input.from_address,
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get transaction status from LI.FI",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn lifi_status(&self, Parameters(input): Parameters<LifiStatusInput>) -> CallToolResult {
        tools::lifi_status(&input.tx_hash, input.bridge.as_deref())
            .await
            .to_response()
    }

    #[tool(
        description = "Get supported chains from LI.FI",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn lifi_chains(&self) -> CallToolResult {
        tools::lifi_chains().await.to_response()
    }

    #[tool(
        description = "Get chain details from LI.FI",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn lifi_chain(&self, Parameters(input): Parameters<LifiChainInput>) -> CallToolResult {
        tools::lifi_chain(input.chain).await.to_response()
    }

    #[tool(
        description = "Get supported tokens from LI.FI",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn lifi_tokens(&self, Parameters(input): Parameters<LifiTokensInput>) -> CallToolResult {
        tools::lifi_tokens(Some(input.chain_id)).await.to_response()
    }

    #[tool(
        description = "Get available tools from LI.FI",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn lifi_tools(&self) -> CallToolResult {
        tools::lifi_tools().await.to_response()
    }

    #[tool(
        description = "Get supported bridges from LI.FI",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn lifi_bridges(&self) -> CallToolResult {
        tools::lifi_bridges().await.to_response()
    }

    #[tool(
        description = "Get supported exchanges from LI.FI",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn lifi_exchanges(&self) -> CallToolResult {
        tools::lifi_exchanges().await.to_response()
    }

    #[tool(
        description = "Get gas prices for a chain from LI.FI",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn lifi_gas(&self, Parameters(input): Parameters<LifiGasInput>) -> CallToolResult {
        tools::lifi_gas(input.chain_id).await.to_response()
    }

    #[tool(
        description = "Get cross-chain connections from LI.FI",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn lifi_connections(
        &self,
        Parameters(input): Parameters<LifiConnectionsInput>,
    ) -> CallToolResult {
        tools::lifi_connections(input.from_chain, input.to_chain)
            .await
            .to_response()
    }

    #[tool(
        description = "Get just the transaction data from a LI.FI quote (convenience wrapper)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn lifi_get_transaction(
        &self,
        Parameters(input): Parameters<LifiQuoteInput>,
    ) -> CallToolResult {
        tools::lifi_get_transaction(
            input.from_chain,
            &input.from_token,
            input.to_chain,
            &input.to_token,
            &input.amount,
            &input.from_address,
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get updated transaction data for a route step from LI.FI (pass step JSON from a route response)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn lifi_step_transaction(
        &self,
        Parameters(input): Parameters<LifiStepTransactionInput>,
    ) -> CallToolResult {
        tools::lifi_step_transaction(&input.step_json)
            .await
            .to_response()
    }

    #[tool(
        description = "Get one token by address or symbol from LI.FI",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn lifi_token(&self, Parameters(input): Parameters<LifiTokenInput>) -> CallToolResult {
        tools::lifi_token(input.chain_id, &input.token)
            .await
            .to_response()
    }

    #[tool(
        description = "Get cross-chain quote by output amount from LI.FI (how much to send to receive exactly to_amount)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn lifi_quote_to_amount(
        &self,
        Parameters(input): Parameters<LifiQuoteToAmountInput>,
    ) -> CallToolResult {
        tools::lifi_quote_to_amount(
            input.from_chain,
            &input.from_token,
            input.to_chain,
            &input.to_token,
            &input.to_amount,
            &input.from_address,
            input.to_address.as_deref(),
            input.slippage,
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get a LI.FI quote for a bridge/swap followed by contract calls on the destination chain (beta). Calls format: [{\"fromAmount\":\"...\",\"fromTokenAddress\":\"0x...\",\"toContractAddress\":\"0x...\",\"toContractCallData\":\"0x...\",\"toContractGasLimit\":\"...\"}]",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn lifi_contract_calls(
        &self,
        Parameters(input): Parameters<LifiContractCallsInput>,
    ) -> CallToolResult {
        tools::lifi_contract_calls(
            input.from_chain,
            &input.from_token,
            input.to_chain,
            &input.to_token,
            &input.to_amount,
            &input.from_address,
            &input.calls,
            input.fallback_address.as_deref(),
            input.slippage,
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get cross-chain transfers sent or received by a wallet from LI.FI (last 30 days unless from_timestamp; page with next/previous cursors)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn lifi_transfers(
        &self,
        Parameters(input): Parameters<LifiTransfersInput>,
    ) -> CallToolResult {
        tools::lifi_transfers(
            &input.wallet,
            input.status.as_deref(),
            input.limit,
            input.next.as_deref(),
            input.previous.as_deref(),
            input.from_timestamp,
            input.to_timestamp,
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get status of a LI.Fuel gas refuel from LI.FI",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn lifi_gas_status(
        &self,
        Parameters(input): Parameters<LifiGasStatusInput>,
    ) -> CallToolResult {
        tools::lifi_gas_status(&input.tx_hash).await.to_response()
    }

    // =========================================================================
    // VELORA
    // =========================================================================

    #[tool(
        description = "Get swap price/route from Velora (ParaSwap)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn velora_price(
        &self,
        Parameters(input): Parameters<VeloraPriceInput>,
    ) -> CallToolResult {
        tools::velora_price(
            &input.src_token,
            &input.dest_token,
            &input.amount,
            Some(&input.chain),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Build swap transaction from Velora (ParaSwap)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn velora_transaction(
        &self,
        Parameters(input): Parameters<VeloraTxInput>,
    ) -> CallToolResult {
        tools::velora_transaction(
            &input.user_address,
            &input.price_route,
            Some(&input.chain),
            input.slippage.as_deref(),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get supported tokens from Velora",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn velora_tokens(
        &self,
        Parameters(input): Parameters<VeloraChainInput>,
    ) -> CallToolResult {
        tools::velora_tokens(Some(&input.chain)).await.to_response()
    }

    #[tool(
        description = "Get swap price route and transaction data in one call from Velora (ParaSwap); lower rate limits, no RFQ. Returns calldata only; nothing is sent",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn velora_swap(&self, Parameters(input): Parameters<VeloraSwapInput>) -> CallToolResult {
        tools::velora_swap(
            &input.src_token,
            &input.dest_token,
            &input.amount,
            &input.user_address,
            input.side.as_deref(),
            input.slippage,
            input.receiver.as_deref(),
            Some(&input.chain),
        )
        .await
        .to_response()
    }

    // =========================================================================
    // ENSO
    // =========================================================================

    #[tool(
        description = "Get swap route from Enso",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn enso_route(&self, Parameters(input): Parameters<EnsoRouteInput>) -> CallToolResult {
        tools::enso_route(
            &input.from_token,
            &input.to_token,
            &input.amount,
            &input.from_address,
            Some(&input.chain_id),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get token price from Enso",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn enso_price(&self, Parameters(input): Parameters<EnsoPriceInput>) -> CallToolResult {
        tools::enso_price(&input.token, Some(&input.chain_id))
            .await
            .to_response()
    }

    #[tool(
        description = "Get token balances from Enso",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn enso_balances(
        &self,
        Parameters(input): Parameters<EnsoBalancesInput>,
    ) -> CallToolResult {
        tools::enso_balances(&input.address, Some(&input.chain_id))
            .await
            .to_response()
    }

    #[tool(
        description = "Bundle multiple DeFi actions into one transaction via Enso. Actions format: [{\"protocol\":\"...\",\"action\":\"...\",\"args\":{...}}]",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn enso_bundle(&self, Parameters(input): Parameters<EnsoBundleInput>) -> CallToolResult {
        tools::enso_bundle(
            &input.from_address,
            &input.actions_json,
            Some(&input.chain_id),
            input.routing_strategy.as_deref(),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get swap quote from Enso (output amount and route, no transaction data)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn enso_quote(&self, Parameters(input): Parameters<EnsoQuoteInput>) -> CallToolResult {
        tools::enso_quote(
            &input.from_token,
            &input.to_token,
            &input.amount,
            input.from_address.as_deref(),
            Some(&input.chain_id),
            input.ignore_aggregators.as_deref(),
            input.effort.as_deref(),
            input.swap_type.as_deref(),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get USD prices of several tokens on one chain from Enso (max 100; null for tokens Enso cannot price)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn enso_prices(&self, Parameters(input): Parameters<EnsoPricesInput>) -> CallToolResult {
        tools::enso_prices(&input.tokens, Some(&input.chain_id))
            .await
            .to_response()
    }

    #[tool(
        description = "Search base and DeFi tokens known to Enso (filter by chain, project, protocol, address, symbol or type; paginated)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn enso_tokens(&self, Parameters(input): Parameters<EnsoTokensInput>) -> CallToolResult {
        tools::enso_tokens(
            input.chain_id.as_deref(),
            input.project.as_deref(),
            input.protocol.as_deref(),
            input.address.as_deref(),
            input.symbol.as_deref(),
            input.token_type.as_deref(),
            input.include_metadata,
            input.page,
            input.page_size,
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get networks supported by Enso",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn enso_networks(&self) -> CallToolResult {
        tools::enso_networks().await.to_response()
    }

    #[tool(
        description = "Get protocols supported by Enso, optionally filtered by chain or slug",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn enso_protocols(
        &self,
        Parameters(input): Parameters<EnsoProtocolsInput>,
    ) -> CallToolResult {
        tools::enso_protocols(input.chain_id.as_deref(), input.slug.as_deref())
            .await
            .to_response()
    }

    #[tool(
        description = "Build an unsigned transaction approving Enso's router (or smart wallet) to spend a token. Nothing is sent",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn enso_approve(
        &self,
        Parameters(input): Parameters<EnsoApproveInput>,
    ) -> CallToolResult {
        tools::enso_approve(
            &input.token,
            &input.amount,
            &input.from_address,
            Some(&input.chain_id),
            input.routing_strategy.as_deref(),
        )
        .await
        .to_response()
    }

    #[tool(
        description = "Get the Enso smart wallet address of an owner from Enso",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn enso_wallet(&self, Parameters(input): Parameters<EnsoWalletInput>) -> CallToolResult {
        tools::enso_wallet(
            &input.from_address,
            Some(&input.chain_id),
            input.routing_strategy.as_deref(),
        )
        .await
        .to_response()
    }

    // =========================================================================
    // PYTH (additional)
    // =========================================================================

    #[tool(
        description = "List Pyth price feeds",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn pyth_feeds(&self, Parameters(input): Parameters<PythFeedsInput>) -> CallToolResult {
        tools::pyth_feeds(input.asset_type.as_deref())
            .await
            .to_response()
    }

    #[tool(
        description = "Get known Pyth price feeds",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn pyth_known_feeds(&self) -> CallToolResult {
        tools::pyth_known_feeds().await.to_response()
    }

    #[tool(
        description = "Get the latest Pyth publisher stake caps update (requires PYTH_API_KEY or config_set_pyth)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn pyth_stake_caps(&self) -> CallToolResult {
        tools::pyth_stake_caps().await.to_response()
    }

    // =========================================================================
    // CONFIG
    // =========================================================================

    #[tool(
        description = "Initialize ethcli config file. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn config_init(&self) -> CallToolResult {
        tools::config_init().await.to_response()
    }

    #[tool(
        description = "Get the path to ethcli config file",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn config_path(&self) -> CallToolResult {
        tools::config_path().await.to_response()
    }

    #[tool(
        description = "Show safe ethcli config status without exposing config contents",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn config_show(&self) -> CallToolResult {
        tools::config_show().await.to_response()
    }

    #[tool(
        description = "Validate ethcli config file",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn config_validate(&self) -> CallToolResult {
        tools::config_validate().await.to_response()
    }

    #[tool(
        description = "Set Etherscan API key in config. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn config_set_etherscan_key(
        &self,
        Parameters(input): Parameters<ConfigKeyInput>,
    ) -> CallToolResult {
        tools::config_set_etherscan_key(&input.key)
            .await
            .to_response()
    }

    #[tool(
        description = "Set Tenderly credentials in config. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn config_set_tenderly(
        &self,
        Parameters(input): Parameters<ConfigTenderlyInput>,
    ) -> CallToolResult {
        tools::config_set_tenderly(&input.account, &input.project, &input.key)
            .await
            .to_response()
    }

    #[tool(
        description = "Set Moralis API key in config. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn config_set_moralis(
        &self,
        Parameters(input): Parameters<ConfigKeyInput>,
    ) -> CallToolResult {
        tools::config_set_moralis(&input.key).await.to_response()
    }

    #[tool(
        description = "Set Alchemy API key in config. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn config_set_alchemy(
        &self,
        Parameters(input): Parameters<ConfigKeyInput>,
    ) -> CallToolResult {
        tools::config_set_alchemy(&input.key).await.to_response()
    }

    #[tool(
        description = "Set Dune API key in config. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn config_set_dune(
        &self,
        Parameters(input): Parameters<ConfigKeyInput>,
    ) -> CallToolResult {
        tools::config_set_dune(&input.key).await.to_response()
    }

    #[tool(
        description = "Set Solodit API key in config. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn config_set_solodit(
        &self,
        Parameters(input): Parameters<ConfigKeyInput>,
    ) -> CallToolResult {
        tools::config_set_solodit(&input.key).await.to_response()
    }

    #[tool(
        description = "Set Pyth API key in config (required by Pyth Hermes since the Pyth Core upgrade; get one at https://pythdata.app). Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn config_set_pyth(
        &self,
        Parameters(input): Parameters<ConfigKeyInput>,
    ) -> CallToolResult {
        tools::config_set_pyth(&input.key).await.to_response()
    }

    #[tool(
        description = "Set DefiLlama API key in config (needed for yields data from 2026-11-13, and for Pro endpoints). Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn config_set_defillama(
        &self,
        Parameters(input): Parameters<ConfigKeyInput>,
    ) -> CallToolResult {
        tools::config_set_defillama(&input.key).await.to_response()
    }

    #[tool(
        description = "Set Chainlink Data Streams credentials. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn config_set_chainlink(
        &self,
        Parameters(input): Parameters<ConfigChainlinkInput>,
    ) -> CallToolResult {
        tools::config_set_chainlink(&input.key, &input.secret)
            .await
            .to_response()
    }

    #[tool(
        description = "Add debug RPC endpoint. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn config_add_debug_rpc(
        &self,
        Parameters(input): Parameters<ConfigDebugRpcInput>,
    ) -> CallToolResult {
        tools::config_add_debug_rpc(&input.url).await.to_response()
    }

    #[tool(
        description = "Remove debug RPC endpoint. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn config_remove_debug_rpc(
        &self,
        Parameters(input): Parameters<ConfigDebugRpcInput>,
    ) -> CallToolResult {
        tools::config_remove_debug_rpc(&input.url)
            .await
            .to_response()
    }

    // =========================================================================
    // ENDPOINTS
    // =========================================================================

    #[tool(
        description = "List configured RPC endpoints",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn endpoints_list(
        &self,
        Parameters(input): Parameters<EndpointsChainInput>,
    ) -> CallToolResult {
        tools::endpoints_list(Some(&input.chain))
            .await
            .to_response()
    }

    #[tool(
        description = "Add a new RPC endpoint with optional auto-optimization. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn endpoints_add(
        &self,
        Parameters(input): Parameters<EndpointsAddInput>,
    ) -> CallToolResult {
        tools::endpoints_add(&input.url, input.chain.as_deref(), input.no_optimize)
            .await
            .to_response()
    }

    #[tool(
        description = "Remove an RPC endpoint. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn endpoints_remove(
        &self,
        Parameters(input): Parameters<EndpointsUrlInput>,
    ) -> CallToolResult {
        tools::endpoints_remove(&input.url).await.to_response()
    }

    #[tool(
        description = "Check health of RPC endpoints",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn endpoints_health(
        &self,
        Parameters(input): Parameters<EndpointsHealthInput>,
    ) -> CallToolResult {
        tools::endpoints_health(Some(&input.chain), input.probes)
            .await
            .to_response()
    }

    #[tool(
        description = "Enable a disabled RPC endpoint. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn endpoints_enable(
        &self,
        Parameters(input): Parameters<EndpointsUrlInput>,
    ) -> CallToolResult {
        tools::endpoints_enable(&input.url).await.to_response()
    }

    #[tool(
        description = "Disable an RPC endpoint. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn endpoints_disable(
        &self,
        Parameters(input): Parameters<EndpointsUrlInput>,
    ) -> CallToolResult {
        tools::endpoints_disable(&input.url).await.to_response()
    }

    #[tool(
        description = "Optimize/rank RPC endpoints by performance. Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn endpoints_optimize(
        &self,
        Parameters(input): Parameters<EndpointsOptimizeInput>,
    ) -> CallToolResult {
        tools::endpoints_optimize(input.url.as_deref(), input.chain.as_deref())
            .await
            .to_response()
    }

    #[tool(
        description = "Test RPC endpoint for archive support",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn endpoints_test(
        &self,
        Parameters(input): Parameters<EndpointsUrlInput>,
    ) -> CallToolResult {
        tools::endpoints_test(&input.url).await.to_response()
    }

    // =========================================================================
    // CHAINLIST
    // =========================================================================

    #[tool(
        description = "Search EVM chains by name or chain ID from chainlist.org (2500+ chains)",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn chainlist_search(
        &self,
        Parameters(input): Parameters<ChainlistSearchInput>,
    ) -> CallToolResult {
        tools::chainlist_search(&input.query, input.testnets)
            .await
            .to_response()
    }

    #[tool(
        description = "List public RPC endpoints for a chain from chainlist.org with tracking/privacy info",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn chainlist_rpcs(
        &self,
        Parameters(input): Parameters<ChainlistChainInput>,
    ) -> CallToolResult {
        tools::chainlist_rpcs(&input.chain).await.to_response()
    }

    #[tool(
        description = "Add public RPC endpoints for a chain from chainlist.org to local config (prefers no-tracking endpoints). Requires ETHCLI_MCP_ENABLE_WRITE_TOOLS=1.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn chainlist_add(
        &self,
        Parameters(input): Parameters<ChainlistAddInput>,
    ) -> CallToolResult {
        tools::chainlist_add(&input.chain, input.max)
            .await
            .to_response()
    }

    #[tool(
        description = "List all known EVM chains supported by ethcli",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn chainlist_list(
        &self,
        Parameters(input): Parameters<ChainlistListInput>,
    ) -> CallToolResult {
        tools::chainlist_list(input.testnets).await.to_response()
    }

    // =========================================================================
    // HEALTH CHECK
    // =========================================================================

    #[tool(
        description = "Health check - verify ethcli-mcp and ethcli are working",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn health(&self) -> CallToolResult {
        tools::health().await.to_response()
    }
}

// Server handler implementation
#[tool_handler(router = self.tool_router)]
impl ServerHandler for EthcliMcpServer {
    /// Every tool call goes through here. A `fields` argument is taken out
    /// and applies to every ethcli run the tool makes (`--fields`).
    async fn call_tool(
        &self,
        mut request: rmcp::model::CallToolRequestParams,
        context: rmcp::service::RequestContext<rmcp::RoleServer>,
    ) -> Result<rmcp::model::CallToolResponse, rmcp::ErrorData> {
        let fields = take_fields_argument(request.arguments.as_mut())?;
        if fields.is_some() && !self.fields_tools.contains(request.name.as_ref()) {
            return Err(rmcp::ErrorData::invalid_params(
                format!(
                    "`fields` is not available on {}: it changes state",
                    request.name
                ),
                None,
            ));
        }
        let tcc = rmcp::handler::server::tool::ToolCallContext::new(self, request, context);
        executor::FIELDS
            .scope(fields, self.tool_router.call(tcc))
            .await
    }

    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(server_implementation())
            .with_instructions(
                "Comprehensive Ethereum CLI tools: transaction analysis, account queries, \
                 contract interactions, ENS, gas prices, DEX quotes, oracles (Chainlink/Pyth), \
                 security checks (GoPlus/Solodit), portfolio tracking, and more. \
                 Supports multiple chains: ethereum, polygon, arbitrum, optimism, base, etc. \
                 Also supports gnosis, fantom, linea, zksync, scroll, blast, mantle, and any chain by ID. \
                 Tools that change local config or remote state (annotated readOnlyHint=false) \
                 are disabled unless the server runs with ETHCLI_MCP_ENABLE_WRITE_TOOLS=1. \
                 For an unknown address start with contract_inspect; for a transaction use \
                 tx_analyze with full=true; for several contract reads use rpc_multicall.",
            )
    }
}

/// MCP `serverInfo`: report ethcli-mcp's own name/version.
///
/// `Implementation::from_build_env()` is evaluated inside rmcp, so it reported
/// `rmcp` and rmcp's version instead of this server.
fn server_implementation() -> Implementation {
    Implementation::new(env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"))
}

/// Verify ethcli is available and get version
async fn verify_ethcli() -> anyhow::Result<String> {
    use tokio::process::Command;

    // Same lookup the executor uses for every tool call
    let ethcli = executor::find_ethcli_binary()?;

    let output = Command::new(&ethcli)
        .arg("--version")
        .stdin(std::process::Stdio::null())
        .output()
        .await
        .map_err(|e| anyhow::anyhow!("Failed to execute ethcli at {}: {}", ethcli.display(), e))?;

    if !output.status.success() {
        anyhow::bail!("ethcli --version failed. Is ethcli installed correctly?");
    }

    let version = String::from_utf8_lossy(&output.stdout);
    Ok(version.trim().to_string())
}

/// The text to print instead of starting the server, for `--version` or `--help`
fn info_for_args(args: impl IntoIterator<Item = String>) -> Option<String> {
    let version = format!("ethcli-mcp {}", env!("CARGO_PKG_VERSION"));
    args.into_iter().find_map(|arg| match arg.as_str() {
        "--version" | "-V" => Some(version.clone()),
        "--help" | "-h" => Some(format!(
            "{version}\nMCP server exposing ethcli as tools, over stdio.\n\n\
             Usage: ethcli-mcp [--version] [--help]\n\n\
             Environment:\n  \
             ETHCLI_PATH                       Absolute path to the ethcli binary\n  \
             ETHCLI_MCP_ENABLE_WRITE_TOOLS=1   Enable tools that change config or remote state"
        )),
        _ => None,
    })
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    if let Some(text) = info_for_args(std::env::args().skip(1)) {
        // The server never starts here, so stdout isn't carrying the protocol
        #[allow(clippy::print_stdout)]
        {
            println!("{text}");
        }
        return Ok(());
    }

    // Initialize logging to stderr (NEVER stdout!)
    tracing_subscriber::registry()
        .with(
            fmt::layer()
                .with_writer(std::io::stderr)
                .with_ansi(false)
                .with_target(false),
        )
        .with(EnvFilter::from_default_env().add_directive("ethcli_mcp=info".parse()?))
        .init();

    tracing::info!(
        version = env!("CARGO_PKG_VERSION"),
        "Starting ethcli-mcp server"
    );

    // Verify ethcli is available
    match verify_ethcli().await {
        Ok(ethcli_version) => {
            tracing::info!(ethcli_version = %ethcli_version, "ethcli verified");
        }
        Err(e) => {
            tracing::warn!(error = %e, "ethcli verification failed - some tools may not work");
        }
    }

    // Create server and run with STDIO transport
    let server = EthcliMcpServer::new();
    let service = server.serve(stdio()).await?;

    tracing::info!("ethcli-mcp server ready");

    // Wait for completion
    service.waiting().await?;

    tracing::info!("ethcli-mcp server shutting down");

    Ok(())
}

#[cfg(test)]
mod server_info_tests {
    use super::*;

    #[test]
    fn server_info_is_ethcli_mcp_not_rmcp() {
        let info = EthcliMcpServer::new().get_info();
        assert_eq!(info.server_info.name, "ethcli-mcp");
        assert_eq!(info.server_info.version, env!("CARGO_PKG_VERSION"));
        assert!(info
            .instructions
            .unwrap_or_default()
            .contains("ETHCLI_MCP_ENABLE_WRITE_TOOLS=1"));
    }
}

#[cfg(test)]
mod info_tests {
    use super::info_for_args;

    fn info(args: &[&str]) -> Option<String> {
        info_for_args(args.iter().map(ToString::to_string))
    }

    #[test]
    fn version_and_help_print_instead_of_starting_the_server() {
        let version = format!("ethcli-mcp {}", env!("CARGO_PKG_VERSION"));
        assert_eq!(info(&["--version"]), Some(version.clone()));
        assert_eq!(info(&["-V"]), Some(version.clone()));
        assert!(info(&["--help"]).unwrap().starts_with(&version));
        assert!(info(&["-h"]).unwrap().contains("Usage:"));
        assert_eq!(info(&[]), None);
        assert_eq!(info(&["--other"]), None);
    }
}

#[cfg(test)]
mod annotation_tests {
    use super::*;
    use regex::Regex;
    use std::collections::HashMap;

    /// tools.rs function name -> the argv its ArgsBuilder chain produces
    /// (literal command path and flags, with placeholder values), and whether
    /// it calls `require_write_tools_enabled`.
    fn tool_function_argv() -> HashMap<String, (Vec<String>, bool)> {
        let src = include_str!("tools.rs");
        let src = src.split("#[cfg(test)]").next().unwrap();
        let fn_re = Regex::new(r"pub async fn (\w+)\s*[<(]").unwrap();
        let step_re = Regex::new(
            r#"ArgsBuilder::new\("([^"]+)"\)|\.subcommand\("([^"]+)"\)|\.opt_flag\("([^"]+)"|\.opt\("([^"]+)""#,
        )
        .unwrap();
        let starts: Vec<_> = fn_re
            .captures_iter(src)
            .map(|c| (c.get(0).unwrap().start(), c[1].to_string()))
            .collect();
        let mut out = HashMap::new();
        for (i, (start, name)) in starts.iter().enumerate() {
            let end = starts.get(i + 1).map_or(src.len(), |(s, _)| *s);
            let body = &src[*start..end];
            let mut argv = Vec::new();
            for c in step_re.captures_iter(body) {
                if let Some(m) = c.get(1).or_else(|| c.get(2)).or_else(|| c.get(3)) {
                    argv.push(m.as_str().to_string());
                } else if let Some(m) = c.get(4) {
                    argv.push(m.as_str().to_string());
                    argv.push("value".to_string());
                }
            }
            out.insert(
                name.clone(),
                (argv, body.contains("require_write_tools_enabled(")),
            );
        }
        out
    }

    /// MCP tool name -> the tools.rs function it calls
    fn registered_tool_functions() -> HashMap<String, String> {
        let src = include_str!("main.rs");
        let fn_re = Regex::new(r"async fn (\w+)\s*\(").unwrap();
        let call_re = Regex::new(r"tools::(\w+)\s*\(").unwrap();
        src.split("#[tool(")
            .skip(1)
            .filter_map(|chunk| {
                let name = fn_re.captures(chunk)?[1].to_string();
                let call = call_re.captures(chunk)?[1].to_string();
                Some((name, call))
            })
            .collect()
    }

    #[test]
    fn mutating_tools_are_annotated_as_writes() {
        let functions = tool_function_argv();
        let calls = registered_tool_functions();
        let tools = EthcliMcpServer::tool_router().list_all();
        assert!(tools.len() > 500, "found {} tools", tools.len());

        let mut problems = Vec::new();
        for tool in &tools {
            let name = tool.name.to_string();
            let Some((argv, gated)) = calls.get(&name).and_then(|f| functions.get(f)) else {
                problems.push(format!("{name}: could not find its tools.rs function"));
                continue;
            };
            let argv: Vec<&str> = argv.iter().map(String::as_str).collect();
            let writes = *gated || executor::is_mutating_command(&argv);

            let read_only = tool.annotations.as_ref().and_then(|a| a.read_only_hint);
            let description = tool.description.as_deref().unwrap_or_default();
            if writes {
                if read_only != Some(false) {
                    problems.push(format!("{name}: writes but read_only_hint={read_only:?}"));
                }
                if !description.contains("ETHCLI_MCP_ENABLE_WRITE_TOOLS=1") {
                    problems.push(format!("{name}: description must mention write gating"));
                }
            } else if read_only != Some(true) {
                problems.push(format!(
                    "{name}: read-only but read_only_hint={read_only:?}"
                ));
            }
            if tool
                .annotations
                .as_ref()
                .and_then(|a| a.open_world_hint)
                .is_none()
            {
                problems.push(format!("{name}: missing open_world_hint"));
            }
        }
        problems.sort();
        assert!(problems.is_empty(), "{}", problems.join("\n"));
    }

    /// Tools for the LI.FI, CoW, Enso, 0x, Kyber, Velora, Pyth, CoinGecko,
    /// DefiLlama and Moralis commands added in ethcli #245/#247: all
    /// registered, all read-only.
    #[test]
    fn new_aggregator_and_data_tools_are_registered_read_only() {
        let expected = [
            "lifi_token",
            "lifi_quote_to_amount",
            "lifi_contract_calls",
            "lifi_transfers",
            "lifi_gas_status",
            "cowswap_order_status",
            "cowswap_orders_by_tx",
            "cowswap_orders_by_uids",
            "cowswap_app_data",
            "cowswap_surplus",
            "enso_quote",
            "enso_prices",
            "enso_tokens",
            "enso_networks",
            "enso_protocols",
            "enso_approve",
            "enso_wallet",
            "zerox_chains",
            "zerox_gasless_price",
            "zerox_gasless_quote",
            "zerox_gasless_status",
            "kyberswap_swap",
            "velora_swap",
            "pyth_stake_caps",
            "gecko_rwas_list",
            "gecko_rwas_markets",
            "gecko_rwas_get",
            "gecko_rwas_issuers",
            "gecko_rwas_issuer",
            "gecko_rwas_tickers",
            "gecko_rwas_chart",
            "gecko_wallets_balances",
            "gecko_wallets_transfers",
            "gecko_wallets_trades",
            "gecko_wallets_pnl",
            "gecko_news",
            "gecko_insights",
            "gecko_coins_supply_breakdown",
            "gecko_onchain_token_price_multi",
            "gecko_onchain_tokens_multi",
            "gecko_onchain_pool_trades",
            "gecko_onchain_token_trades",
            "llama_yields_earn",
            "llama_yields_earn_history",
            "llama_yields_verified",
            "llama_yields_verified_pool",
            "llama_yields_verified_history",
            "llama_yields_borrow_markets",
            "llama_yields_borrow_history",
            "llama_yields_borrow_routes",
            "llama_yields_loops",
            "moralis_wallet_insight",
            "moralis_discovery_token_score_history",
        ];
        let tools = EthcliMcpServer::tool_router().list_all();
        let calls = registered_tool_functions();
        for name in expected {
            let tool = tools
                .iter()
                .find(|t| t.name == name)
                .unwrap_or_else(|| panic!("{name} is not registered"));
            assert_eq!(
                tool.annotations.as_ref().and_then(|a| a.read_only_hint),
                Some(true),
                "{name}"
            );
            assert_eq!(calls.get(name).map(String::as_str), Some(name), "{name}");
        }
    }

    #[test]
    fn existing_tools_accept_new_optional_fields_and_old_inputs() {
        let quote: ZeroxQuoteInput = serde_json::from_value(serde_json::json!({
            "sell_token": "0xa", "buy_token": "0xb", "sell_amount": "1", "taker": "0xc"
        }))
        .unwrap();
        assert!(!quote.allowance_holder);
        let price: ZeroxPriceInput = serde_json::from_value(serde_json::json!({
            "sell_token": "0xa", "buy_token": "0xb", "sell_amount": "1", "taker": "0xc",
            "allowance_holder": true
        }))
        .unwrap();
        assert!(price.allowance_holder);
        let pyth: PythPriceInput =
            serde_json::from_value(serde_json::json!({"symbols": "ETH/USD"})).unwrap();
        assert_eq!(pyth.at, None);
        let pyth: PythPriceInput =
            serde_json::from_value(serde_json::json!({"symbols": "ETH/USD", "at": 1704067200}))
                .unwrap();
        assert_eq!(pyth.at, Some(1_704_067_200));
    }
}

#[cfg(test)]
mod toolset_tests {
    use super::*;

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn all_by_default_and_groups_core_and_names_select() {
        let all = names(&[
            "contract_inspect",
            "contract_abi",
            "curve_pools",
            "curve_router_route",
            "tenderly_vnets",
            "tx_analyze",
        ]);
        assert_eq!(select_tools(&all, None).0, all);
        assert_eq!(select_tools(&all, Some("")).0, all);
        assert_eq!(select_tools(&all, Some("core,ALL")).0, all);

        let (keep, unknown) = select_tools(&all, Some("core"));
        assert_eq!(
            keep,
            names(&["contract_inspect", "contract_abi", "tx_analyze"])
        );
        assert!(unknown.is_empty());

        let (keep, unknown) = select_tools(&all, Some(" curve , tenderly_vnets, nope "));
        assert_eq!(
            keep,
            names(&["curve_pools", "curve_router_route", "tenderly_vnets"])
        );
        assert_eq!(unknown, names(&["nope"]));
    }

    #[test]
    fn every_core_tool_exists_in_this_build() {
        let all: Vec<String> = EthcliMcpServer::tool_router()
            .list_all()
            .into_iter()
            .map(|tool| tool.name.to_string())
            .collect();
        let missing: Vec<&&str> = CORE_TOOLS
            .iter()
            .filter(|name| !all.iter().any(|tool| tool == *name))
            .collect();
        assert!(
            missing.is_empty(),
            "core tools missing from this build: {missing:?}"
        );
    }
}

#[cfg(test)]
mod fields_tests {
    use super::*;

    #[test]
    fn fields_is_published_only_on_read_only_json_tools() {
        let server = EthcliMcpServer::new();
        let tools = server.tool_router.list_all();
        let mut with = 0;
        for tool in &tools {
            let has = tool.input_schema["properties"].get(FIELDS_PARAM).is_some();
            let read_only = tool
                .annotations
                .as_ref()
                .and_then(|a| a.read_only_hint)
                .unwrap_or(false);
            let expected = read_only && tool.name != "health";
            assert_eq!(has, expected, "{}", tool.name);
            assert_eq!(server.fields_tools.contains(tool.name.as_ref()), expected);
            with += usize::from(has);
        }
        assert!(with > 100, "only {with} tools take fields");
        for name in ["health", "address_add", "config_set_alchemy"] {
            assert!(!server.fields_tools.contains(name), "{name}");
        }
    }

    #[test]
    fn fields_argument_is_taken_out_before_the_tool_sees_it() {
        let mut args = serde_json::json!({"hash": "0x1", "fields": "hash,value"})
            .as_object()
            .unwrap()
            .clone();
        assert_eq!(
            take_fields_argument(Some(&mut args)).unwrap().as_deref(),
            Some("hash,value")
        );
        assert!(!args.contains_key(FIELDS_PARAM));
        assert_eq!(take_fields_argument(Some(&mut args)).unwrap(), None);
        assert_eq!(take_fields_argument(None).unwrap(), None);
        let mut bad = serde_json::json!({"fields": 3})
            .as_object()
            .unwrap()
            .clone();
        assert!(take_fields_argument(Some(&mut bad)).is_err());
    }
}
