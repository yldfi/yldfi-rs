# ethcli LLM Quick Reference

Condensed reference for LLM context. For full docs see CLAUDE.md.

## Global Flags
```
--chain <name>       Chain: ethereum|polygon|arbitrum|optimism|base|bsc|avalanche
--etherscan-key <k>  Etherscan API key (or ETHERSCAN_API_KEY env)
-v/-vv/-vvv          Verbosity level
-q/--quiet           Suppress progress output
```

Etherscan API no longer serves Scroll (534352), Moonbeam (1284), Moonriver (1285)
or Swell (1923): Etherscan-backed commands (contract abi/source/creation/call,
account history, gas) fail fast there; RPC commands still work.

## Core Commands

### Transaction Analysis
```bash
ethcli tx <hash>                    # Analyze transaction
ethcli tx <hash> --enrich           # With Etherscan enrichment
ethcli tx <hash> --full --json      # + call trace, block time and, if it failed, the decoded revert reason
                                    # (fee, index in block and net balance_changes are always there)
                                    # balance_changes: native lines with "partial": true are NOT final
                                    # (internal ETH transfers unseen); --full traces and makes them exact
ethcli tx <hash> --full --graph     # Mermaid flowchart: one node per address, one edge per transfer
ethcli tx <hash> --rpc-url <url>    # Against one endpoint (e.g. a local fork)
ethcli tx -f hashes.txt             # From file
ethcli tx --stdin                   # From stdin
ethcli tx <h1> <h2> --batch-size 10 # Parallel batch
```

### Account Operations
```bash
ethcli account balance <addr>       # ETH balance (supports ENS)
ethcli account balance <a1> <a2>    # Multiple (uses multicall)
ethcli account txs <addr>           # Transaction history
ethcli account erc20 <addr>         # ERC20 transfers
ethcli account erc20 <addr> -o ndjson   # One JSON object per line (also txs, internal-txs, ...)
ethcli account txs <addr> --all --json  # Whole history (1,000 rows/request, past the 10k window; --max-pages N, default 10)
                                    # -> {"complete": bool, "count", "rows": [...]}; check complete before totals
ethcli account txs <addr> --all --csv   # CSV with a header line (also internal-txs, erc20, rpc multicall)
ethcli account funded-by <addr>     # First funder (paid explorer endpoint, else earliest incoming transfer)
ethcli account labels <addr>...     # Explorer name tags (Pro Plus), address book and built-in labels
ethcli account approvals <addr>     # Open approvals, exposure = min(allowance, balance), Permit2, EIP-7702; check `complete`
ethcli account erc721 <addr>        # NFT transfers
ethcli account info <addr>          # Comprehensive info
```

### Contract Operations
```bash
ethcli contract abi <addr>          # Download ABI (JSON)
ethcli contract source <addr>       # Download source code (Etherscan, else Sourcify, else Blockscout)
ethcli contract source <addr> --list | --function <name> | --grep <regex> | --file <name>   # Only the part needed
ethcli contract inspect <addr>      # Everything in one call: kind, proxy, name, creator, token, Safe, functions
                                    # Clones with immutable args (Sudoswap pairs, wighawag, Solady): proxy.immutable_args
ethcli contract storage <addr> <var> [keys...]   # Storage variable by name, decoded (Sourcify layout; proxies followed)
ethcli contract storage <addr> --list            # Layout: name, slot, offset, type
ethcli contract creation <addr>     # Creation tx & deployer
ethcli contract verify-status <addr> # Verification status
```

### Safe (read-only)
```bash
ethcli safe info <safe>                 # owners, threshold, nonce, version, modules, guard, fallback handler (on chain)
ethcli safe queue <safe>                # pending txs (nonce >= on-chain nonce): who signed, who has not
ethcli safe tx <safeTxHash>             # one tx, calldata decoded, MultiSend batches unpacked
ethcli safe history <safe> --limit 20   # executed txs, newest first (--offset to page)
```
`info` is on chain (any chain); the others use the Safe Transaction Service
(no key needed; `SAFE_API_KEY` raises the rate limit). `safeTxHash` is the
Safe's EIP-712 hash, not the chain transaction hash.

### Bytecode Analysis
```bash
ethcli contract selectors <addr>    # Extract function selectors (evmole)
ethcli contract sel <addr> --lookup # With 4byte.directory lookup
ethcli contract sel <addr> --follow-proxy --lookup
                                     # Implementation selectors for proxies
ethcli contract disassemble <addr>  # Full opcode disassembly
ethcli contract dis <addr> --limit 50 # Limit output
ethcli contract opcodes <addr>      # Opcode frequency stats
ethcli contract analyze <addr>      # Combined security analysis
ethcli contract az <addr> --lookup  # With signature lookup
ethcli contract analyze <addr> --follow-proxy --lookup --dispatcher --checks
                                      # Unverified/proxy review: handler map + guard heuristics
                                      # analyze also adds `inferred` (evmole storage layout, CFG summary,
                                      # CBOR compiler metadata) and a `calls` summary; --no-inference skips them
ethcli contract fingerprint <addr>  # Compiler + version, metadata hash, min EVM version, pipeline guess,
                                     # optimizer_runs_hint (+ evidence pcs), fallback-only dispatcher
ethcli contract decompile <addr> [--backend evmdec|heimdall|all]
                                     # Optional external decompilers, cross-checked first
ethcli contract match <addr> --artifact out/X.sol/X.json [--contract X] [--creation-tx <hash>] [--build-info out/build-info/<id>.json]
                                     # exact / partial (ignoring metadata, NOT verified) /
                                     # partial_unverified_metadata (metadata bytes may hide code) / mismatch
                                     # --diff: aligned artifact vs deployed opcodes per differing function
ethcli contract calls <addr> [--block N] [--follow-proxy] [--lookup] [--json]
                                      # Every CALL/DELEGATECALL/STATICCALL/CALLCODE/CREATE/CREATE2: pc, function,
                                      # target/selector/value/args provenance (constant, storage slot, calldata
                                      # offset, msg_sender, call_return, keccak, unresolved); per function ORIGIN,
                                      # CALLER, guards, DELEGATECALL, SELFDESTRUCT, CREATE, SSTORE; `coverage`.
                                      # Inferred: unresolved = unknown. Budgets: --max-steps, --timeout (s)
ethcli contract twins <addr> [--json] # Verified same/similar code (Etherscan SimilarMatch, Blockscout twin;
                                      # code hash compared) + Sourcify/Blockscout exact|partial match.
                                      # --submit-similarity WRITES: publishes a Sourcify match
```

`contract decompile` needs the external `evmdec` (on PATH or `EVMDEC_PATH`),
or `heimdall` (`HEIMDALL_PATH`) with `--backend heimdall|all`; heimdall runs
only as `decompile <bytecode> --include-sol --skip-resolving` with an empty
HOME and HTTP sent to a dead proxy;
without it, it prints install steps, ethcli's own facts and a Dedaub link.
ethcli fetches the code (following proxies, naming the implementation used),
writes it to a temp file and runs only `evmdec decompile <file> --json` with
an empty environment (PATH only) and `--timeout` (default 60 s, killed on
expiry). Output: the cross-check first (coverage, sensitive opcodes the text
does not show, evmole vs evmdec types, "not found by evmdec" items, which are
not facts), then the pseudo-Solidity labelled heuristic. `contract match`
masks immutables and library addresses (reporting their deployed values and
whether every position agrees) and compares metadata separately; on a
mismatch it gives the first differing offset, the function (source map + AST
with `forge build --ast`, else dispatcher ranges) and a per-function table.
Rebuild procedure: `skills/bytecode-to-source/SKILL.md`.

### ENS Resolution
```bash
ethcli ens resolve <name>           # ENS to address
ethcli ens lookup <addr>            # Reverse lookup
ethcli ens namehash <name>          # Compute namehash
```

### Token Operations
```bash
ethcli token info <addr>            # Token metadata
ethcli token balance <token> <wallet> # Token balance
ethcli token holders <addr>         # Top holders
ethcli token supply <addr>          # Total supply
```

### Gas Oracle
```bash
ethcli gas oracle                   # Current gas prices
ethcli gas estimate <gwei>          # Confirmation time for a gas price
ethcli gas cost <to> [data] [-s sig -a "args"] [--from a] [--value wei] [--no-usd] [--rpc-url u] --chain base
                                    # Execution + L1 data fee (OP-stack, Arbitrum), native and USD
ethcli gas history                  # Historical gas
```

### Signature Lookup
```bash
ethcli sig fn <selector>            # Function by 4-byte selector
ethcli sig lookup <hex>             # Selector or topic: picks fn or event by length
ethcli sig error <revert data>      # Error(string), Panic(uint256) or custom error, decoded

# A reverted `rpc call`, `contract call` or `rpc multicall` entry reports the
# decoded error itself ("Call reverted: InsufficientBalance(5, 10)"); with
# --json the output has "reverted": true and a "revert" object.
ethcli sig event <topic>            # Event by topic hash
ethcli sig encode "transfer(address,uint256)" # Get selector
```

### Cast Utilities
```bash
ethcli cast to-wei 1.5 eth          # ETH to wei
ethcli cast from-wei <wei> eth      # Wei to ETH
ethcli cast to-hex 255              # Decimal to hex
ethcli cast from-hex 0xff           # Hex to decimal
ethcli cast keccak "text"           # Keccak256 hash
ethcli cast index <key_type> <key> <slot>   # Storage slot of a mapping entry
ethcli cast sig "fn(type,type)"     # Function selector
ethcli cast abi-encode "fn(t,t)" v1 v2  # ABI encode
ethcli cast abi-decode "fn(t,t)" <data> # ABI decode
ethcli cast checksum <addr>         # Checksum address
ethcli cast concat-hex 0x1 0x2      # Concatenate hex
```

### RPC Direct Calls
```bash
ethcli rpc block latest             # Get latest block
ethcli rpc block <num>              # Get block by number (decimal or hex)
ethcli rpc block 0x1406f40          # Hex block numbers supported
ethcli rpc call <to> <data>         # eth_call
ethcli rpc call <to> -s "balanceOf(address)" -a <addr> -d uint256 -b <block> --json
ethcli rpc code <addr>              # Contract bytecode
ethcli rpc code <addr> --summary    # Size, code hash, EIP-7702 delegate (no bytecode)
ethcli rpc storage <addr> <slot>    # Storage slot
ethcli rpc receipt <hash>           # Transaction receipt
ethcli rpc tx <hash>                # Transaction by hash (eth_getTransactionByHash)
ethcli rpc balance <addr> -b <block> --json   # Native balance in wei and ether
ethcli rpc block-at 2024-01-31      # Block for a time (date, @unix timestamp, or age like 7d)
ethcli rpc call <to> -s "totalSupply()" -d uint256 -b 2024-01-31   # --block also takes a time
# A plain date = 00:00 UTC at the START of that day (state before anything on that date).
# End of day: use the next day's date or 2024-01-31T23:59:59Z. Times are UTC.
ethcli rpc nonce <addr>             # Account nonce
# Block where a value changed (binary search; needs archive state). One of:
# a call "<addr> <sig>(<returns>) [args]", --balance, --storage <addr> <slot>, --code, --nonce
ethcli rpc find-change --code <addr> --from 6000000            # deployment block
ethcli rpc find-change "<token> balanceOf(address)(uint256) <holder>" --from 2024-01-01 --to latest --json
# Assumes one change in (from, to]; with several it finds one boundary. --all repeats
# the search after each change (misses a value that changes and changes back). JSON has rpc_calls,
# single_change_assumed (true without --all), and a warning when --all finds several changes.
# When the FIRST change matters, use --all and read changes[0].

# Many calls at one block in one request (Multicall3), decoded, in input order.
# Use this instead of looping `rpc call` / `contract call`.
ethcli rpc multicall "<addr> totalSupply()(uint256)" "<addr> balanceOf(address)(uint256) <holder>"
ethcli rpc multicall -f calls.txt --block 21000000 --json      # one call per line; "-" reads stdin
ethcli rpc multicall "<addr> pricePerShare()(uint256)" --block-range 21000000:21070000:7200   # time series
```

`--json` works on every command: it selects JSON on commands that have an
output option (`-o json`) and is ignored, with a note, on those that do not.
`--fields a,b.c` keeps only those fields of the JSON or NDJSON output (dot
paths into nested objects, applied to each element of an array; missing fields
are left out). It implies `--json` and fails with `invalid_argument`: before
running, on a command that changes state or when another format was chosen;
after running, when a read command printed no JSON object or array. With JSON output, or whenever stdout is not a
terminal (`ETHCLI_ERROR_FORMAT=json|text` overrides), a failure prints one line on stderr,
`{"error":{"code":"...","message":"...","hint":"..."}}` (`hint` optional), and
exits non-zero. Codes: `invalid_argument`, `not_verified`, `missing_api_key`,
`unauthorized`, `rate_limited`, `unsupported_chain`, `not_found`, `rpc_error`,
`internal`. No `--rpc-url` is needed for past blocks or traces: an archive or
debug-capable endpoint is chosen automatically. The JSON-RPC method names
(`eth_getTransactionReceipt`, `eth_getBalance`, ...) are accepted as aliases
of the `rpc` subcommands.

### Event Logs
```bash
ethcli logs -c <contract> -e "Transfer(address,address,uint256)" -f <from> -t <to>
ethcli logs -c <contract> --since 7d    # Last 7 days
ethcli logs -c <contract> --resume      # Resumable fetch
ethcli logs -c <contract> --allow-partial  # Exit 0 with a warning if only some chunks fail (default: error)
ethcli logs ... --format json|ndjson    # Output format
```

## Aggregation Commands

### Price (multi-source)
```bash
ethcli price ETH                    # By symbol
ethcli price <token> --at <date|time|7d|block>   # Historical price (DefiLlama), with the time of the price point
ethcli price <token_addr>           # By address
ethcli price ETH --sources gecko,llama # Specific sources
```

### Portfolio
```bash
ethcli portfolio <wallet>           # All token balances
ethcli portfolio <wallet> --exclude-spam # Filter spam
```

### Quote (DEX aggregators)
```bash
ethcli quote best ETH USDC <amount> # Best quote
ethcli quote compare ETH USDC <amt> # Compare all
ethcli quote from openocean ETH USDC <amt> # Specific source
# velora-delta is a second Velora source: a gasless order, output already net of gas, no tx data.
# propamm = market-maker pools priced per block (mainnet majors). Conditional: listed in
#   conditional_quotes, never best_quote; holds only in blocks from builders with the maker's update.
# No --sender: CowSwap, LI.FI and Enso are priced for a placeholder address
#   (placeholder_sender in the output) and return no transaction data.
# --sender <wallet that will sign>: needed for transaction data; never an example address.
# aggregation.outliers = sources under half the median (ignored in avg/spread);
#   aggregation.high_outliers = sources over twice the median (check before use).
```

### Yields
```bash
ethcli yields                       # All DeFi yields
ethcli yields --project aave        # Filter by project
ethcli yields --chain ethereum      # Filter by chain
```

### NFTs (multi-source)
```bash
ethcli nfts <wallet>                # NFT holdings
ethcli nfts <wallet> --chain ethereum
```

## Direct API Commands

### Alchemy (requires ALCHEMY_API_KEY)
```bash
ethcli alchemy balances <addr>
ethcli alchemy nft get-nfts <addr>
ethcli alchemy nft contracts-for-owner <addr>   # replaces retired collections-for-owner
ethcli alchemy nft contract-metadata <contract> # replaces retired collection-metadata/search-contract-metadata
ethcli alchemy nft is-holder <addr> <contract>  # via getNFTsForOwner
ethcli alchemy nft is-spam <contract>           # replaces retired spam-contracts
ethcli alchemy transfers <addr> --category erc20
ethcli alchemy trace-tx <hash>
ethcli alchemy notify list-webhooks       # alias webhooks; needs ALCHEMY_NOTIFY_TOKEN (dashboard Data -> Webhooks, AUTH TOKEN)
ethcli alchemy gas-manager list-policies  # alias gas-sponsorship; needs ALCHEMY_ACCESS_KEY (dashboard -> Security, Gas Manager perms)
```
Removed 2026-09-30 (Alchemy NFT sunset, no replacement): `summarize-attributes`, `compute-rarity`, `invalidate-contract`, `is-airdrop`, `sales`.
Removed 2026-09-30 (Alchemy Simulation API sunset): `ethcli alchemy simulation asset-changes|execution`; use `ethcli simulate call ... --via tenderly|debug|alchemy` or `ethcli alchemy debug trace-call`.

### CoinGecko (optional COINGECKO_API_KEY)
```bash
ethcli gecko coin bitcoin
ethcli gecko price bitcoin,ethereum --vs usd
ethcli gecko markets --per-page 100
```

### DefiLlama
```bash
ethcli llama tvl aave
ethcli llama price ethereum:<token>
ethcli llama yields --chain ethereum
```

### Moralis (requires MORALIS_API_KEY)
Fantom is blocked for Moralis calls (Moralis removed Fantom on 2026-05-29).
The `moralis market` and `moralis volume` groups, the legacy `moralis discovery`
list/filter commands, and `token stats|exchange-new-tokens|exchange-bonding-tokens|
exchange-graduated-tokens|by-symbols|pairs-stats|pair-snipers|bonding-status`
were removed after Moralis deleted those endpoints on 2026-06-04;
`token holders-historical` was removed after its 2026-07-31 sunset.
Replacements: `moralis token search` (Token Search), `moralis token trending`,
`moralis analytics batch|timeseries` and `moralis discovery token-analytics`
(Token Analytics), `moralis token pair-stats`, `moralis token holders-summary`.
`moralis discovery token-score` remains (EVM chains only).

```bash
ethcli moralis balance <addr>
ethcli moralis tokens <addr>
ethcli moralis defi-positions <addr>
```

### Chainlink (RPC-based, no key)
```bash
ethcli chainlink price ETH          # Current price
ethcli chainlink price ETH --block <n> # Historical
ethcli chainlink oracles            # List known oracles
```

### Dune (requires DUNE_API_KEY)
```bash
ethcli dune query <id>              # Run query
ethcli dune results <id>            # Get results
```

### Uniswap
```bash
ethcli uniswap pool <addr>          # Pool state (on-chain)
ethcli uniswap eth-price            # ETH price (subgraph)
ethcli uniswap top-pools 10         # Top pools by TVL
ethcli uniswap positions <addr>     # LP positions (subgraph)
ethcli uniswap position <id>                      # Value a v3 position on-chain (fees cross-checked with a collect eth_call)
ethcli uniswap position <id> --version v4         # Value a v4 position
ethcli uniswap position --v2 <pair> --owner <a>   # Share of a v2-style pair (Sushi etc.)
ethcli uniswap lp-positions --owner <addr>        # Every open v3 and v4 position, valued (--all adds closed ones)
ethcli uniswap lp-positions --owner <addr> --version v4 --from-block <n>   # v4 ids from PositionManager Transfer logs, confirmed with ownerOf
```

### Yearn/Kong
```bash
ethcli kong vaults list
ethcli kong vaults get --chain-id 1 <addr>
ethcli kong strategies list
```

### GoPlus Security
```bash
ethcli goplus token <addr> --chain-id 1  # Token security
ethcli goplus address <addr> --chain-id 1 # Address security
```

### Solodit (requires SOLODIT_API_KEY)
```bash
ethcli solodit search "reentrancy" --impact HIGH
ethcli solodit search --impact HIGH,MEDIUM --tag Oracle --language Solidity --reported 90
ethcli solodit search "oracle" --protocol-category DeFi --forked Compound --reported-after 2024-01-01
ethcli solodit get <slug|id|url>   # best-effort: API has no get-by-id; searches + exact match
```
Filters: --impact(HIGH|MEDIUM|LOW|GAS) --firm --tag --protocol --protocol-category --forked
--language --finder --min-finders --max-finders --reported(30|60|90|alltime|after)
--reported-after --min-quality/--min-rarity(0-5) --sort(recency|quality|rarity)
--sort-dir(desc|asc) --page(>=1) --limit(1-100). Rate limit 20 req/60s.

### Dune SIM (removed)
Dune Sim shut down 2026-08-01 (yldfi-rs issue #64): `ethcli dsim`, `--source dsim`,
`config set-dune-sim` and DUNE_SIM_API_KEY are gone. Use `ethcli portfolio` /
`ethcli nfts`. Dune Analytics (`ethcli dune`) is unaffected.

### Curve
```bash
ethcli curve pools                  # List pools
ethcli curve pool <addr>            # Pool details
ethcli curve volumes                # Volume data
ethcli curve prices volume <chain> [--start ts] [--end ts] [--interval day]  # USD volume (prices API)
ethcli curve router route <from> <to> # Find swap route
```

### Exchange Data (`cex`, alias `ccxt`)
```bash
ethcli cex ticker BTC/USDT -e binance            # -e: binance bitget okx bybit coinbase kraken hyperliquid lighter
ethcli cex ticker ETH/USDC:USDC -e hyperliquid   # perps: BASE/USDC:USDC
ethcli cex order-book BTC/USDT --limit 10
ethcli cex ohlcv BTC/USDT --timeframe 1h --limit 100
ethcli cex trades ETH/USDT -e okx
ethcli cex markets -e kraken --quote USD
ethcli cex compare BTC/USDT                      # same pair on every exchange
```

### Blacklist (Spam Token Filtering)
```bash
ethcli blacklist scan <token>       # Scan token security
ethcli blacklist scan-portfolio <wallet> --auto-blacklist
ethcli blacklist list               # List blacklisted tokens
ethcli blacklist add <token> --reason "Scam"
ethcli blacklist check <token>      # Check if blacklisted
```

## DEX Aggregator Commands

### 1inch (Swap API v6.1; requires 1INCH_API_KEY)
```bash
ethcli 1inch quote <src> <dst> <amt>
ethcli 1inch swap <src> <dst> <amt> <from>
```

### De¹ (formerly OpenOcean)
```bash
ethcli openocean quote <in> <out> <amt>            # amt in wei; --gas-price in gwei
ethcli openocean swap <in> <out> <amt> <account>
ethcli openocean reverse-quote <in> <out> <amt>    # amt human-readable
```

### KyberSwap
```bash
ethcli kyberswap routes <in> <out> <amt>
```

### 0x (optional ZEROX_API_KEY)
```bash
ethcli 0x quote <sell> <buy> <amt> <taker>
ethcli 0x price <sell> <buy> <amt> <taker>
```

### CowSwap (MEV-protected)
```bash
ethcli cowswap quote <sell> <buy> <amt> <from>
ethcli cowswap order <uid>
ethcli cowswap trades <owner> [--limit N] [--offset N]
ethcli cowswap competition [auction_id] [--tx-hash <tx>]   # omit both = latest
ethcli cowswap cancel-orders --uid <uid,...> <signature>
```

### LI.FI (cross-chain)
```bash
ethcli lifi quote <from_chain> <token> <to_chain> <token> <amt> <addr>
ethcli lifi chains
```

### Velora/ParaSwap
```bash
ethcli velora price <src> <dst> <amt>   # api.velora.xyz, Augustus v6.2 routes
```

### Enso (requires ENSO_API_KEY)
```bash
ethcli enso route <in> <out> <amt> <from>
```

### Pyth (requires PYTH_API_KEY or `ethcli config set-pyth <k>`; key from https://pythdata.app)
```bash
ethcli pyth price BTC/USD
ethcli pyth search "ETH"
```

## Simulation & Tracing

```bash
ethcli simulate call <contract> --sig "fn(types)" <args>
ethcli simulate call ... --via tenderly|anvil|debug|trace|alchemy   # alchemy = debug_traceCall
ethcli simulate call ... --trace --decode-internal --label 0x...:name
ethcli simulate call ... --via anvil --fork-url <rpc> --fork-block-number -10
ethcli simulate tx <hash> --decode-internal --trace-depth 6
ethcli simulate tx <hash> --via debug            # decoded call tree (names, args, events); no Foundry needed
ethcli simulate tx <hash> --via debug --raw      # raw callTracer JSON
```

`--sig` is encoded natively; Foundry is only needed for `--via cast` (default) / `--via anvil` and for non-canonical signatures. `--data` skips encoding.

## Tenderly (requires TENDERLY_ACCESS_KEY, TENDERLY_ACCOUNT, TENDERLY_PROJECT)

```bash
ethcli tenderly vnets list --project <p> --account <a>
ethcli tenderly vnets create --slug <s> --network-id 1 ...
ethcli tenderly vnets admin --vnet <id> set-balance <addr> 10eth ...
ethcli tenderly vnets admin --vnet <id> simulate-tx --from <addr> --to <addr> --data 0x... ...
ethcli tenderly vnets admin --vnet <id> simulate-bundle '[{"from":"0x...","to":"0x..."}]' ...
ethcli tenderly wallets list ...
ethcli tenderly contracts add <addr> --network 1 ...
ethcli tenderly contracts encode-state --network 1 '{"0xToken":{"value":{"balances[0xHolder]":"1000"}}}'
```
Tenderly renamed Virtual TestNets to Virtual Environments
(`/api/public/v1/.../environments`); the `/vnets` routes used here still work.
Removed (no public Tenderly endpoint): `contracts verify|update`,
`alerts add-destination|remove-destination`, `alerts webhooks test`,
`actions enable|disable|invoke|logs|source|update-source` (use
`actions stop|resume|get-call`), `simulate tx --via tenderly`.

## Agent skills

Skills under `skills/` are embedded in the binary (build.rs; the crate keeps a
copy in `crates/ethcli/skills/`, checked against `skills/` by a test).

```bash
ethcli skills list [--json]          # name, version, computedHash (skills-lock v2 algorithm)
ethcli skills show <name> [--file F]
ethcli skills install [--target claude|codex|dir] [--project] [--dir P] [--name N]... [--force]
ethcli skills update                 # refresh files unchanged since ethcli wrote them
ethcli skills status [--json]        # current | outdated | modified | missing | not_shipped
```

claude: `$CLAUDE_CONFIG_DIR/skills` or `~/.claude/skills` (project `.claude/skills`);
codex: `~/.agents/skills` (project `.agents/skills`); dir: `<P>/<name>/`. Writes
are atomic; each is recorded in `skills-installed.json` in the ethcli config
folder (`ETHCLI_CONFIG_DIR` honoured). Files not written by ethcli are refused
without `--force` (which keeps `.bak-<unix time>`). `upgrade` runs the new
binary's `skills update` and only warns on failure. `install`/`update` are in
`MUTATING_COMMANDS`.

## Configuration

```bash
ethcli config init                  # Create config file
ethcli config path                  # Show config path
ethcli config show                  # Display config (secrets masked; --show-secrets for raw)
ethcli config validate              # Validate config
ethcli config set-etherscan-key <k> # Set API key
ethcli config set-tenderly --key <k> --account <a> --project <p>
ethcli config set-pyth <k>          # Pyth Hermes API key (or --stdin)
ethcli config set-defillama <k>     # DefiLlama key; its yields need one from 2026-11-13 (or --stdin)
ethcli endpoints add <url>          # Add RPC endpoint (auto-detects; exits non-zero if unreachable)
ethcli endpoints add <url> --no-optimize  # Add without testing it
ethcli endpoints add <url> --node-type archive  # Mark as archive node
ethcli endpoints add <url> --node-type full --has-debug --priority 10
ethcli endpoints list               # List endpoints
ethcli endpoints list --archive     # Filter archive nodes only
ethcli endpoints optimize --all     # Optimize all
ethcli endpoints health --probes 1  # Check endpoint health quickly
ethcli doctor                       # Diagnose issues
```

## Environment Variables

| Variable | Required For | Description |
|----------|-------------|-------------|
| ETHERSCAN_API_KEY | Optional | Higher rate limits |
| BLOCKSCOUT_API_KEY | Optional | Blockscout multichain API for verified-source fallback (keyless per-chain hosts otherwise) |
| ETHCLI_NO_PROXY | Optional | Disable HTTP proxy auto-detection |
| ALCHEMY_API_KEY | alchemy commands | Alchemy API |
| ALCHEMY_NOTIFY_TOKEN | alchemy notify | Webhooks auth token (`config set-alchemy-notify-token`) |
| ALCHEMY_ACCESS_KEY | alchemy gas-manager | Gas Manager access key (`config set-alchemy-access-key`) |
| MORALIS_API_KEY | moralis commands | Moralis API |
| COINGECKO_API_KEY | Optional | CoinGecko Pro |
| DUNE_API_KEY | dune commands | Dune Analytics |
| TENDERLY_ACCESS_KEY | tenderly commands | Tenderly API |
| THEGRAPH_API_KEY | uniswap subgraph | The Graph |
| GOPLUS_APP_KEY | Optional | GoPlus batch queries |
| GOPLUS_APP_SECRET | Optional | GoPlus batch queries |
| 1INCH_API_KEY | 1inch commands | 1inch API |
| ZEROX_API_KEY | Optional | 0x higher limits |
| ENSO_API_KEY | enso commands | Enso Finance |
| SOLODIT_API_KEY | solodit commands | Solodit DB |
| PYTH_API_KEY | pyth price, price --source pyth | Pyth Hermes (required since Pyth Core upgrade) |
| CHAINLINK_API_KEY | chainlink streams | Data Streams (mainnet by default) |
| CHAINLINK_USER_SECRET | chainlink streams | Data Streams |

## Output Formats

Most commands support: `--output json|table|ndjson` or `-o json|table|ndjson`

## Aliases

| Alias | Command |
|-------|---------|
| t | tx |
| acc | account |
| addr | address |
| c | contract |
| tok | token |
| g | gas |
| ep | endpoints |
| cfg | config |
| log | logs |
| p | price |
| pf | portfolio |
| nft | nfts |
| q | quote |
| y | yields |
| uni | uniswap |
| ccxt | cex |
| yearn | kong |
| gp | goplus |
| sld | solodit |
| bl | blacklist |
| oneinch | 1inch |
| oo | openocean |
| kyber | kyberswap |
| zerox | 0x |
| cow | cowswap |
| li.fi | lifi |
| paraswap | velora |
