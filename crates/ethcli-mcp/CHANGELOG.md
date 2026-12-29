# Changelog

## [0.6.18](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.6.17...ethcli-mcp-v0.6.18) (2026-12-29)


### Bug Fixes

* **lint:** satisfy clippy lints new in Rust 1.101 ([#373](https://github.com/yldfi/yldfi-rs/issues/373)) ([3f12a6b](https://github.com/yldfi/yldfi-rs/commit/3f12a6b1dae027edafaffbc8d26d32387f1b39ee))

## [0.6.17](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.6.16...ethcli-mcp-v0.6.17) (2026-12-15)


### Features

* **ethcli:** optional BLOCKSCOUT_API_KEY for Blockscout's multichain API ([#351](https://github.com/yldfi/yldfi-rs/issues/351)) ([215fe0d](https://github.com/yldfi/yldfi-rs/commit/215fe0db43426806bee655a4c93f2da0e129b4fe))

## [0.6.16](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.6.15...ethcli-mcp-v0.6.16) (2026-11-25)


### Bug Fixes

* **ethcli:** hold msg.sender-dependent proxies, detect optimizer-off code, harden explorer fetches ([#338](https://github.com/yldfi/yldfi-rs/issues/338)) ([a10acdd](https://github.com/yldfi/yldfi-rs/commit/a10acddc3637ca54c5d8938dda5ec38f81fddc3d))

## [0.6.15](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.6.14...ethcli-mcp-v0.6.15) (2026-11-24)


### Features

* **ethcli:** confirm proxies before following, EVM bounds and runs bucket in fingerprint ([#334](https://github.com/yldfi/yldfi-rs/issues/334)) ([e863851](https://github.com/yldfi/yldfi-rs/commit/e86385167e5ca642a48f33c965c8f898fda58701))

## [0.6.14](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.6.13...ethcli-mcp-v0.6.14) (2026-11-24)


### Features

* **ethcli:** list Uniswap v4 positions in uniswap lp-positions ([#332](https://github.com/yldfi/yldfi-rs/issues/332)) ([c47ef4b](https://github.com/yldfi/yldfi-rs/commit/c47ef4bf6f91d2c75b9938fdc93f5f77fa1425c5))

## [0.6.13](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.6.12...ethcli-mcp-v0.6.13) (2026-11-24)


### Features

* **ethcli:** follow clones with immutable args to the implementation ([#323](https://github.com/yldfi/yldfi-rs/issues/323)) ([2849289](https://github.com/yldfi/yldfi-rs/commit/2849289471fb7f6598d6be4c05a3959c6656b80b))

## [0.6.12](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.6.11...ethcli-mcp-v0.6.12) (2026-11-24)


### Features

* **ethcli:** match --diff, optimizer runs hint, fallback-only executors ([#320](https://github.com/yldfi/yldfi-rs/issues/320)) ([e7487ca](https://github.com/yldfi/yldfi-rs/commit/e7487ca50652476eeebcfe11d6a3b810f5a9312b))

## [0.6.11](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.6.10...ethcli-mcp-v0.6.11) (2026-11-23)


### Features

* **ethcli:** contract calls, inferred bytecode facts and verified twins ([#312](https://github.com/yldfi/yldfi-rs/issues/312)) ([b4a2205](https://github.com/yldfi/yldfi-rs/commit/b4a2205f69066b80dcb64c3ce8ba33f040bb7192))
* **ethcli:** contract decompile, fingerprint and match for unverified contracts ([#311](https://github.com/yldfi/yldfi-rs/issues/311)) ([b95ece2](https://github.com/yldfi/yldfi-rs/commit/b95ece2a2a0f5e9fb82a32f2f465ce71aa58aff0))

## [0.6.10](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.6.9...ethcli-mcp-v0.6.10) (2026-11-23)


### Features

* **ethcli:** --fields projection and JSON error objects (CLI and MCP) ([#304](https://github.com/yldfi/yldfi-rs/issues/304)) ([557ee4b](https://github.com/yldfi/yldfi-rs/commit/557ee4bc9a8ce9fe904fa65351cafef465bba8d8))
* **ethcli:** account approvals with amount at risk ([#307](https://github.com/yldfi/yldfi-rs/issues/307)) ([4f5a82c](https://github.com/yldfi/yldfi-rs/commit/4f5a82c63ac38b9734cacb9bbd1599b4ef95dbe5))
* **ethcli:** contract storage reads variables by name from the storage layout ([#303](https://github.com/yldfi/yldfi-rs/issues/303)) ([324aa3c](https://github.com/yldfi/yldfi-rs/commit/324aa3c65e4a0f181dbcafe6f4c46d3685610601))
* **ethcli:** L2 fees split into execution and L1 data fee ([#306](https://github.com/yldfi/yldfi-rs/issues/306)) ([c0c39c8](https://github.com/yldfi/yldfi-rs/commit/c0c39c8e3452ab98c65702b72cbafb75a5f83bcc))
* **ethcli:** on-chain Uniswap LP position valuation (v2, v3, v4) ([#309](https://github.com/yldfi/yldfi-rs/issues/309)) ([6f4337c](https://github.com/yldfi/yldfi-rs/commit/6f4337cb256b5e5bc439fe3585c02711cf8e1ce2))
* **ethcli:** read-only safe info, queue, tx and history ([#302](https://github.com/yldfi/yldfi-rs/issues/302)) ([f08a123](https://github.com/yldfi/yldfi-rs/commit/f08a123f7eb312d12459ea0b796f777817b6f7d2))
* **ethcli:** rpc find-change, the block where a value changed ([#305](https://github.com/yldfi/yldfi-rs/issues/305)) ([c2f25f3](https://github.com/yldfi/yldfi-rs/commit/c2f25f362b10d9b272c185d26db3a93179b3434d))
* Moralis active-chains filter and lighter dev builds ([#308](https://github.com/yldfi/yldfi-rs/issues/308)) ([96c31b2](https://github.com/yldfi/yldfi-rs/commit/96c31b21bbcdaf754a6410417b14596a7197d962))

## [0.6.9](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.6.8...ethcli-mcp-v0.6.9) (2026-11-23)


### Features

* **ethcli:** contract source --list, --function, --grep and --file ([#297](https://github.com/yldfi/yldfi-rs/issues/297)) ([3a2e6b7](https://github.com/yldfi/yldfi-rs/commit/3a2e6b7d1dd3c7cf595a6942bde1ed3e85e53e98))
* **ethcli:** price --at for historical prices ([#299](https://github.com/yldfi/yldfi-rs/issues/299)) ([edcc67c](https://github.com/yldfi/yldfi-rs/commit/edcc67cce5574c1acff498d73c71d32a9a0acc09))

## [0.6.8](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.6.7...ethcli-mcp-v0.6.8) (2026-11-18)


### Features

* **ethcli-mcp:** ETHCLI_MCP_TOOLSETS limits the tools the server offers ([#288](https://github.com/yldfi/yldfi-rs/issues/288)) ([1d27fb3](https://github.com/yldfi/yldfi-rs/commit/1d27fb316948d915bd1cb575b526e0a8b4e67c91))
* **ethcli:** account --all paging, funded-by and labels ([#285](https://github.com/yldfi/yldfi-rs/issues/285)) ([8b6468f](https://github.com/yldfi/yldfi-rs/commit/8b6468fab3c500609ddc8b3e3ea5b79d75cd22b4))
* **ethcli:** tx --graph draws who paid whom as a Mermaid flowchart ([#287](https://github.com/yldfi/yldfi-rs/issues/287)) ([2ba2cec](https://github.com/yldfi/yldfi-rs/commit/2ba2cec3a7379ab04703205a7e7f894aa76a390b))

## [0.6.7](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.6.6...ethcli-mcp-v0.6.7) (2026-11-18)


### Features

* **ethcli:** fee, net balance changes, block time and revert reason in tx ([#282](https://github.com/yldfi/yldfi-rs/issues/282)) ([5405361](https://github.com/yldfi/yldfi-rs/commit/54053612b2d9ad97c7a91f467c177e4725e5e5fc))


### Bug Fixes

* **ethcli:** make tx balance changes right for native-token swaps ([#284](https://github.com/yldfi/yldfi-rs/issues/284)) ([081bb0e](https://github.com/yldfi/yldfi-rs/commit/081bb0ebd3313dab61ebaf4382fb285ed92c711c))

## [0.6.6](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.6.5...ethcli-mcp-v0.6.6) (2026-11-18)


### Features

* **ethcli:** add contract inspect, a one-call overview of an address ([#279](https://github.com/yldfi/yldfi-rs/issues/279)) ([1739375](https://github.com/yldfi/yldfi-rs/commit/1739375828f12fb07eb89fb9fd072733c1ec0613))

## [0.6.5](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.6.4...ethcli-mcp-v0.6.5) (2026-11-18)


### Features

* **ethcli:** add prop AMM quotes as a conditional quote source (new pamm crate) ([#275](https://github.com/yldfi/yldfi-rs/issues/275)) ([e4cddba](https://github.com/yldfi/yldfi-rs/commit/e4cddba7811ab8355c31b4e18c4504bc9249fd75))
* **ethcli:** decode revert reasons in rpc call, contract call and rpc multicall ([#274](https://github.com/yldfi/yldfi-rs/issues/274)) ([4f20ec8](https://github.com/yldfi/yldfi-rs/commit/4f20ec8e5c8a77b72bc39331243269f5e8834956))

## [0.6.4](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.6.3...ethcli-mcp-v0.6.4) (2026-11-18)


### Features

* **ethcli:** accept a date, timestamp or age for --block, and add rpc block-at ([#272](https://github.com/yldfi/yldfi-rs/issues/272)) ([8c33565](https://github.com/yldfi/yldfi-rs/commit/8c33565e56b3e2f0264e59886711f228c6660bdc))

## [0.6.3](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.6.2...ethcli-mcp-v0.6.3) (2026-11-18)


### Features

* **ethcli:** add Velora Delta as a quote source ([#269](https://github.com/yldfi/yldfi-rs/issues/269)) ([e7b3503](https://github.com/yldfi/yldfi-rs/commit/e7b35037f964c8484086feee7a4ef038993153eb))
* **ethcli:** JSON output for rpc and contract call, rpc tx and balance, --json on every command ([#266](https://github.com/yldfi/yldfi-rs/issues/266)) ([bae900c](https://github.com/yldfi/yldfi-rs/commit/bae900ca806c2387b029f6368091bc329dbf6d42))
* **ethcli:** rpc multicall for batched and time-series reads ([#267](https://github.com/yldfi/yldfi-rs/issues/267)) ([7970e18](https://github.com/yldfi/yldfi-rs/commit/7970e182bb714474f8754d6879b50b1be12d3e2b))

## [0.6.2](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.6.1...ethcli-mcp-v0.6.2) (2026-11-17)


### Features

* **ethcli:** placeholder sender, outlier flags and Velora decimals for swap quotes ([#262](https://github.com/yldfi/yldfi-rs/issues/262)) ([3d1bd6f](https://github.com/yldfi/yldfi-rs/commit/3d1bd6f1499fec8e9a1e80c12d15bb751e10cebd))

## [0.6.1](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.6.0...ethcli-mcp-v0.6.1) (2026-11-16)


### Features

* **ethcli-mcp:** add tools for new LI.FI, CoW, Enso, 0x, Kyber, Velora, Pyth, CoinGecko, DefiLlama and Moralis commands ([#249](https://github.com/yldfi/yldfi-rs/issues/249)) ([63b159f](https://github.com/yldfi/yldfi-rs/commit/63b159f8ada5c4622afc62d005b02d5a30927471))

## [0.6.0](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.5.2...ethcli-mcp-v0.6.0) (2026-11-09)


### ⚠ BREAKING CHANGES

* None for ethcli-mcp itself. The minor bump came from ethcli's `ConfigFile` change ([#200](https://github.com/yldfi/yldfi-rs/issues/200)) being repeated in this release's commit message.

### Bug Fixes

* **ethcli-mcp:** give endpoints optimize room to finish and save as it goes ([#201](https://github.com/yldfi/yldfi-rs/issues/201)) ([debef3d](https://github.com/yldfi/yldfi-rs/commit/debef3de9072d7413f6a4ad35c48ac587b1c21b9))

## [0.5.2](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.5.1...ethcli-mcp-v0.5.2) (2026-11-09)


### Bug Fixes

* **ethcli-mcp:** keep "Client error: X_API_KEY not configured" unredacted ([#186](https://github.com/yldfi/yldfi-rs/issues/186)) ([6d84c67](https://github.com/yldfi/yldfi-rs/commit/6d84c671a3b0dfaec6e54d530044d7d2e70f502d))

## [0.5.1](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.5.0...ethcli-mcp-v0.5.1) (2026-11-05)


### Bug Fixes

* **ethcli:** accept return types in contract call signatures ([#180](https://github.com/yldfi/yldfi-rs/issues/180)) ([1a339a6](https://github.com/yldfi/yldfi-rs/commit/1a339a6662124593f783b73ba4562ac4999e11ab))

## [0.5.0](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.4.3...ethcli-mcp-v0.5.0) (2026-11-05)


### ⚠ BREAKING CHANGES

* **ethcli:** the MCP tools `ccxt_*` are now `cex_*`, and `price` source labels such as `ccxt-okx` are now `cex-okx`.

### Features

* **ethcli:** rename ccxt to cex now that it uses cexm ([#173](https://github.com/yldfi/yldfi-rs/issues/173)) ([00cd166](https://github.com/yldfi/yldfi-rs/commit/00cd166d9fc6d5948fad7f1e29d4284c429607d3))


### Bug Fixes

* **ethcli-mcp:** print and exit for --version and --help ([#170](https://github.com/yldfi/yldfi-rs/issues/170)) ([d6adf8e](https://github.com/yldfi/yldfi-rs/commit/d6adf8e3d11c82a87dfa0002cdd065aca3cbfe30))

## [0.4.3](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.4.2...ethcli-mcp-v0.4.3) (2026-11-05)


### Bug Fixes

* **ethcli-mcp:** find ethcli when launched through a symlink ([#165](https://github.com/yldfi/yldfi-rs/issues/165)) ([30a3f24](https://github.com/yldfi/yldfi-rs/commit/30a3f247228d6de556a7c56efe1487d284c6f5dd))

## [0.4.2](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.4.1...ethcli-mcp-v0.4.2) (2026-11-04)


### Bug Fixes

* **ethcli-mcp:** don't panic on non-ASCII lines; allow only known prefixes ([#163](https://github.com/yldfi/yldfi-rs/issues/163)) ([dcd5584](https://github.com/yldfi/yldfi-rs/commit/dcd558452efde85a87d4cf7eee074f46b609f908))
* **ethcli-mcp:** only keep exact known key messages unredacted ([#162](https://github.com/yldfi/yldfi-rs/issues/162)) ([6e54fd1](https://github.com/yldfi/yldfi-rs/commit/6e54fd1a56ef6e92061381b4dd668d3f4cee63cf))
* **ethcli:** make the DefiLlama yields shutdown clear to users ([#160](https://github.com/yldfi/yldfi-rs/issues/160)) ([188d5af](https://github.com/yldfi/yldfi-rs/commit/188d5af9add06a924a76ae1da47f9567b6f1c993))

## [0.4.1](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.4.0...ethcli-mcp-v0.4.1) (2026-11-04)


### Bug Fixes

* declare the real minimum Rust versions for ethcli and ethcli-mcp ([#155](https://github.com/yldfi/yldfi-rs/issues/155)) ([efb58fa](https://github.com/yldfi/yldfi-rs/commit/efb58fa5ca68fdd181659eb915f041226d2f5eeb))
* **ethcli-mcp:** keep JSON tool output valid when redacting secrets ([#156](https://github.com/yldfi/yldfi-rs/issues/156)) ([061191f](https://github.com/yldfi/yldfi-rs/commit/061191fd783c87b2e7a5e49af8f9ce8b7906fb70))

## [0.4.0](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.3.3...ethcli-mcp-v0.4.0) (2026-11-04)


### ⚠ BREAKING CHANGES

* `ethcli ccxt` drops the `--testnet` flag, and ticker and order book JSON `timestamp` is null when the venue doesn't report one (Binance order books, Kraken).

### Features

* add cexm exchange market data crate; replace ccxt-rust in ethcli ([#148](https://github.com/yldfi/yldfi-rs/issues/148)) ([d994d3e](https://github.com/yldfi/yldfi-rs/commit/d994d3eb6c4dc9bf03379e9ee315de3ba6c1c1d0))

## [0.3.3](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.3.2...ethcli-mcp-v0.3.3) (2026-10-21)


### Features

* **ethcli:** dune query execute --params ([29dbef4](https://github.com/yldfi/yldfi-rs/commit/29dbef47acc42ee45b8cf957511b4791c6ab4868))


### Bug Fixes

* **ethcli-mcp:** annotate tools, redact errors, fix tool argv gaps ([89afed5](https://github.com/yldfi/yldfi-rs/commit/89afed500a4e0ebe2541a25dd911aaeb4425dc1e))
* **ethcli-mcp:** close subprocess stdin, block flag injection, gate side effects ([84a3c34](https://github.com/yldfi/yldfi-rs/commit/84a3c344cdb61ad5091f89a9aa867e33886f1e27))
* **ethcli-mcp:** sync beacon, solana, lifi and moralis tool args ([657f6c2](https://github.com/yldfi/yldfi-rs/commit/657f6c287b38bcba3a191e99c24d3eb8e752030e))
* **ethcli-mcp:** sync moralis timeseries and cowswap orders args ([59e8e1f](https://github.com/yldfi/yldfi-rs/commit/59e8e1f17b9abaa8bf36cef0d3efe1816ae67d7a))
* **ethcli:** accept the documented quote source names ([c27a464](https://github.com/yldfi/yldfi-rs/commit/c27a4642091e1a0ca3e2c150508c4fd27ea4c201))
* **ethcli:** alerts update keeps the target; --with-metadata can be false ([661676f](https://github.com/yldfi/yldfi-rs/commit/661676f1f58827c65ccde98d5744a8f4d9d04d8f))
* **ethcli:** stop capping account history at block 99,999,999 ([a6f5c17](https://github.com/yldfi/yldfi-rs/commit/a6f5c1762709218d046d7a2b4f57af4f533fafef))

## [0.3.2](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.3.1...ethcli-mcp-v0.3.2) (2026-10-13)


### Bug Fixes

* **ethcli-mcp:** publish the rmcp 3 build ([#119](https://github.com/yldfi/yldfi-rs/issues/119)) ([7c8a85b](https://github.com/yldfi/yldfi-rs/commit/7c8a85b1ebf74863f52bc8643b57aed883e1c132))

## [0.3.1](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.3.0...ethcli-mcp-v0.3.1) (2026-10-03)


### Features

* **ethcli:** add account history block bounds to CLI and MCP ([#86](https://github.com/yldfi/yldfi-rs/issues/86)) ([c0bf7e8](https://github.com/yldfi/yldfi-rs/commit/c0bf7e834647b7121cd5be033ee429a0129ec31b))

## [0.3.0](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.2.4...ethcli-mcp-v0.3.0) (2026-09-25)


### ⚠ BREAKING CHANGES

* **sldt:** Error::Unauthorized and Error::RateLimited now carry data; ApiResponse.rate_limit is Option<RateLimit>; SearchResults gains fields.
* the `volume` and `market` modules, `Client::volume()`, `Client::market()`, the DiscoveryApi list/filter/token methods and their types, and TokenApi::{get_stats, get_exchange_*_tokens, get_by_symbols, get_holders_historical, get_pairs_stats, get_pair_snipers, get_bonding_status} (plus their response types) are removed. DiscoveryApi keeps get_token_analytics and get_token_score, which are still in the spec (scores are EVM-only).
* **pythc:** the default endpoint changed and price requests now fail with DomainError::Unauthorized unless an API key is configured.
* the removed alcmy methods/types, ethcli subcommands and MCP tools no longer exist. Use contracts-for-owner, contract-metadata (openSeaMetadata), is-spam and nfts-for-contract instead.

### Features

* remove sunset Alchemy NFT/Simulation APIs and Dune Sim integration ([#71](https://github.com/yldfi/yldfi-rs/issues/71)) ([416d973](https://github.com/yldfi/yldfi-rs/commit/416d97332c5e39696b10d522465a2b3e65b152b4))


### Bug Fixes

* DEX aggregator, Curve, Uniswap, yields and Kong bugs found by live smoke test ([#81](https://github.com/yldfi/yldfi-rs/issues/81)) ([730e9eb](https://github.com/yldfi/yldfi-rs/commit/730e9eb388557e434fd530c64d8fc1df17e7b9e8))
* market-data aggregators, DefiLlama/CoinGecko parsing, ccxt workarounds, MCP errors ([#78](https://github.com/yldfi/yldfi-rs/issues/78)) ([25af322](https://github.com/yldfi/yldfi-rs/commit/25af322ecce9f7bc291a2b685c1666ed855ee383))
* migrate DEX/aggregator clients off deprecated endpoints (cowp, oinch, vlra, openoc, crv, cgko, dllma) ([#74](https://github.com/yldfi/yldfi-rs/issues/74)) ([1981119](https://github.com/yldfi/yldfi-rs/commit/19811196ca836fa14a4364c8c758895da8411347))
* provider client bugs found by live smoke test (alcmy, tndrly, mrls, gplus) ([#75](https://github.com/yldfi/yldfi-rs/issues/75)) ([8b50186](https://github.com/yldfi/yldfi-rs/commit/8b50186a012a7dbdec8409f0e93287ef1c88c1f7))
* **pythc:** require API key for Pyth Hermes (Pyth Core upgrade) ([#70](https://github.com/yldfi/yldfi-rs/issues/70)) ([91d1d88](https://github.com/yldfi/yldfi-rs/commit/91d1d8861434b157804dc0b52199e2f33bc0ada4))
* remove dead Moralis/Tenderly endpoints, fix Dune API paths ([#73](https://github.com/yldfi/yldfi-rs/issues/73)) ([78db18e](https://github.com/yldfi/yldfi-rs/commit/78db18e22b7eadb8ad71ce3cefdbc21bf4ea117c))
* **sldt:** align Solodit client with the Findings API spec ([#76](https://github.com/yldfi/yldfi-rs/issues/76)) ([a04476e](https://github.com/yldfi/yldfi-rs/commit/a04476e9f20f42b034d0f6fa981dd34181e1765d))

## [0.2.4](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.2.3...ethcli-mcp-v0.2.4) (2026-07-13)


### Features

* **ethcli:** decode debug_traceTransaction traces into labeled call trees ([#65](https://github.com/yldfi/yldfi-rs/issues/65)) ([a3b7319](https://github.com/yldfi/yldfi-rs/commit/a3b731981d2f4d9c267c9af43f1a8e1f7c268475))


### Bug Fixes

* **dsim:** guard Dune Sim sunset, disable removed DeFi Positions ([#66](https://github.com/yldfi/yldfi-rs/issues/66)) ([00cddb0](https://github.com/yldfi/yldfi-rs/commit/00cddb0ae59dbfb87c48d44da5d87aa44b57d61c))

## [0.2.2](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.2.1...ethcli-mcp-v0.2.2) (2026-05-10)


### Features

* add 130+ CLI commands for Alchemy & Moralis, fix formatting ([b580a6e](https://github.com/yldfi/yldfi-rs/commit/b580a6edb67179787771d854bc44dcec5ddfc8c0))
* add 169 MCP tools, fix deserialization bugs across Moralis/CoinGecko/Curve ([92085a1](https://github.com/yldfi/yldfi-rs/commit/92085a1fa7639eb1e2d62f8a0f2a836af264a257))
* add 87 large-effort MCP tools — Curve, CoinGecko, Alchemy, Moralis ([380f7b9](https://github.com/yldfi/yldfi-rs/commit/380f7b9053292570a5e3b3321071d60fc938bcb4))
* add medium-effort API coverage — Tenderly batch, Dune CRUD, CowSwap orders ([5cdcf89](https://github.com/yldfi/yldfi-rs/commit/5cdcf892aab53199aa061021bac41d963be593ce))
* add multi-chain support and chainlist.org integration ([48c3e09](https://github.com/yldfi/yldfi-rs/commit/48c3e0943105f6680e65ec5743362649165b0f52))
* **ethcli-mcp:** add MCP server for ethcli ([f54f4be](https://github.com/yldfi/yldfi-rs/commit/f54f4be0e6b79ef2c18e6738bfeec7c4c73292a2))
* **ethcli-mcp:** expose missing CLI parameters for feature parity ([fb85ffe](https://github.com/yldfi/yldfi-rs/commit/fb85ffe9ad6252119de3c65e92b11b1fe26db3d0))
* **ethcli-mcp:** full feature parity with CLI ([1e5f704](https://github.com/yldfi/yldfi-rs/commit/1e5f704892550f5d95ec9d785964b89bd18ac657))
* **ethcli:** add bytecode analysis and fix MCP bugs ([b74a17c](https://github.com/yldfi/yldfi-rs/commit/b74a17c2c0865fd335506f19fe4711a7c828ac4e))
* **ethcli:** add bytecode guard analysis and stabilize rpc selection ([7b4e3d1](https://github.com/yldfi/yldfi-rs/commit/7b4e3d1f5d96b11b3659d88d7d0f6399c099ec6e))
* **simulate:** support Foundry 1.7 options ([541d308](https://github.com/yldfi/yldfi-rs/commit/541d3081c1d3011c63112cf5c8666b2c88c8e614))
* **tenderly:** full VNet integration with Admin RPC and simulation ([dac43e2](https://github.com/yldfi/yldfi-rs/commit/dac43e202028861fcb80474bf3b807560b6722bd))
* **tenderly:** full VNet integration with Admin RPC and simulation ([bb6d849](https://github.com/yldfi/yldfi-rs/commit/bb6d84985bf33a126c71fbcc0176c9605b219a85))


### Bug Fixes

* add clippy allow for too_many_arguments ([926fab1](https://github.com/yldfi/yldfi-rs/commit/926fab171926c54bd88d104daf18f6b60f65db67))
* address Copilot review feedback for merged PRs ([4bec07c](https://github.com/yldfi/yldfi-rs/commit/4bec07cc1974b1ecb841cad2455ebaf7dbb5cf30))
* address Copilot review feedback for merged PRs ([b497355](https://github.com/yldfi/yldfi-rs/commit/b4973555548a5d2dd7fbcd0cdfcdaa90cdd62a58))
* address Copilot review feedback on PR [#38](https://github.com/yldfi/yldfi-rs/issues/38) ([79c9900](https://github.com/yldfi/yldfi-rs/commit/79c99002ad070ec849364e4194d68d210f1f633f))
* **ethcli-mcp:** fix clippy and formatting issues ([ed6bc0a](https://github.com/yldfi/yldfi-rs/commit/ed6bc0a81865061e55d93dbacae2271744b2041d))
* **ethcli-mcp:** harden MCP execution policy ([8f166a6](https://github.com/yldfi/yldfi-rs/commit/8f166a686cd22d8ecc721f290802d55f2cb8a7a1))
* **ethcli-mcp:** prevent data truncation in MCP tool outputs ([12da461](https://github.com/yldfi/yldfi-rs/commit/12da4612be2f9826971498a3c7a0c7a1c475e5f4))
* **ethcli-mcp:** require amount for set_erc20_balance tool ([47e2528](https://github.com/yldfi/yldfi-rs/commit/47e252830b47a8cea0963e3c75d270a9742e2f45))
* **ethcli:** satisfy workspace clippy ([0296cbb](https://github.com/yldfi/yldfi-rs/commit/0296cbbbf988a5a4ed9d121a00d9c4b85be7bb22))
* **mcp:** add missing from_address param to enso_route ([#34](https://github.com/yldfi/yldfi-rs/issues/34)) ([88c4738](https://github.com/yldfi/yldfi-rs/commit/88c473835585bb4c731d5e1c8ee0728dc1766e2f))
* **mcp:** correct CLI flag names and placement for Alchemy and Moralis tools ([ff55e4d](https://github.com/yldfi/yldfi-rs/commit/ff55e4d074d01d6a6e578bbeae8b098b3d1c3f64))
* **mcp:** correct CLI flag names and placement for Alchemy and Moralis tools ([0ec24b8](https://github.com/yldfi/yldfi-rs/commit/0ec24b8e9b64969c1ae879f58bff695e56ccad1e))
* **mcp:** correct CLI flag names and placement for Alchemy and Moralis tools ([#39](https://github.com/yldfi/yldfi-rs/issues/39)) ([ff55e4d](https://github.com/yldfi/yldfi-rs/commit/ff55e4d074d01d6a6e578bbeae8b098b3d1c3f64))
* **mcp:** fix ~45 critical parameter mismatches across all MCP tool wrappers ([c1ee10b](https://github.com/yldfi/yldfi-rs/commit/c1ee10bca0ef977bd1a7a9f48387d5fe9f48b5cf)), closes [#36](https://github.com/yldfi/yldfi-rs/issues/36)
* **mcp:** pass function signature as positional arg in contract_call ([1a2b72a](https://github.com/yldfi/yldfi-rs/commit/1a2b72a81073b9bdd99874eeb5de65271dc72e59)), closes [#15](https://github.com/yldfi/yldfi-rs/issues/15)
* **mcp:** place -n/--network at correct subcommand level for Alchemy tools ([#43](https://github.com/yldfi/yldfi-rs/issues/43)) ([19c7a7d](https://github.com/yldfi/yldfi-rs/commit/19c7a7d9fcf45118ecb984f6b5b79baf5be0fd3c))
* **mcp:** restore --network flag for Alchemy and Tenderly tools ([ff62ab6](https://github.com/yldfi/yldfi-rs/commit/ff62ab664c3d4db0c7d74c0673f810c068f441ec))
* **mcp:** restore --network flag for Alchemy and Tenderly tools ([4997517](https://github.com/yldfi/yldfi-rs/commit/4997517c07281a1a02961b76c8e267e16c6f3e4b))
* **mcp:** restore --network flag for Alchemy and Tenderly tools ([#41](https://github.com/yldfi/yldfi-rs/issues/41)) ([ff62ab6](https://github.com/yldfi/yldfi-rs/commit/ff62ab664c3d4db0c7d74c0673f810c068f441ec))
* resolve ~45 MCP parameter mismatches + 6 critical CLI bugs ([5d86ba6](https://github.com/yldfi/yldfi-rs/commit/5d86ba6384323977b49ea4c05342f92c5d1489a6))
* resolve ~45 MCP parameter mismatches + 6 critical CLI bugs ([#38](https://github.com/yldfi/yldfi-rs/issues/38)) ([5d86ba6](https://github.com/yldfi/yldfi-rs/commit/5d86ba6384323977b49ea4c05342f92c5d1489a6))
* resolve clippy warnings ([3dcea82](https://github.com/yldfi/yldfi-rs/commit/3dcea82e8af3dcfe0f077365b90098e88f16a75b))
* resolve clippy warnings for too_many_arguments and useless_format ([68ac6d0](https://github.com/yldfi/yldfi-rs/commit/68ac6d035360d87061507928db95dcaf346648ac))
* satisfy latest clippy lints ([c97038b](https://github.com/yldfi/yldfi-rs/commit/c97038b9129d8ddc901fbbf38fbcd8aa05af7d10))
* support explicit contract signatures and dynamic abi decode ([f453b86](https://github.com/yldfi/yldfi-rs/commit/f453b86ce319f74d8a582501574f2c2352c474c2))
* update Enso API client for new endpoints ([1c631e9](https://github.com/yldfi/yldfi-rs/commit/1c631e9eacc6d43813cd5d8160f37a0eb27706f1))

## [0.2.1](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.2.0...ethcli-mcp-v0.2.1) (2026-05-10)

### Features

* **mcp:** expose Foundry 1.7 simulate transaction and call options

### Dependencies

* **mcp:** upgrade rmcp to 1.6

## [0.2.0](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.1.14...ethcli-mcp-v0.2.0) (2026-05-04)

### Features

* **mcp:** expose contract dispatcher mapping and side-effecting handler guard/check heuristics on contract_analyze
* **mcp:** return JSON for token_balance and endpoints_health
* **mcp:** expose proxy following on contract_selectors

### Bug Fixes

* **mcp:** bound endpoints_health to one probe by default and expose the probes argument

## [0.1.14](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.1.13...ethcli-mcp-v0.1.14) (2026-04-22)


### Bug Fixes

* satisfy latest clippy lints ([c97038b](https://github.com/yldfi/yldfi-rs/commit/c97038b9129d8ddc901fbbf38fbcd8aa05af7d10))
* support explicit contract signatures and dynamic abi decode ([f453b86](https://github.com/yldfi/yldfi-rs/commit/f453b86ce319f74d8a582501574f2c2352c474c2))

## [0.1.13](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.1.12...ethcli-mcp-v0.1.13) (2026-02-16)


### Bug Fixes

* **mcp:** place -n/--network at correct subcommand level for Alchemy tools ([#43](https://github.com/yldfi/yldfi-rs/issues/43)) ([19c7a7d](https://github.com/yldfi/yldfi-rs/commit/19c7a7d9fcf45118ecb984f6b5b79baf5be0fd3c))

## [0.1.12](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.1.11...ethcli-mcp-v0.1.12) (2026-02-16)


### Bug Fixes

* **mcp:** restore --network flag for Alchemy and Tenderly tools ([ff62ab6](https://github.com/yldfi/yldfi-rs/commit/ff62ab664c3d4db0c7d74c0673f810c068f441ec))
* **mcp:** restore --network flag for Alchemy and Tenderly tools ([4997517](https://github.com/yldfi/yldfi-rs/commit/4997517c07281a1a02961b76c8e267e16c6f3e4b))
* **mcp:** restore --network flag for Alchemy and Tenderly tools ([#41](https://github.com/yldfi/yldfi-rs/issues/41)) ([ff62ab6](https://github.com/yldfi/yldfi-rs/commit/ff62ab664c3d4db0c7d74c0673f810c068f441ec))

## [0.1.11](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.1.10...ethcli-mcp-v0.1.11) (2026-02-16)


### Bug Fixes

* **mcp:** correct CLI flag names and placement for Alchemy and Moralis tools ([ff55e4d](https://github.com/yldfi/yldfi-rs/commit/ff55e4d074d01d6a6e578bbeae8b098b3d1c3f64))
* **mcp:** correct CLI flag names and placement for Alchemy and Moralis tools ([0ec24b8](https://github.com/yldfi/yldfi-rs/commit/0ec24b8e9b64969c1ae879f58bff695e56ccad1e))
* **mcp:** correct CLI flag names and placement for Alchemy and Moralis tools ([#39](https://github.com/yldfi/yldfi-rs/issues/39)) ([ff55e4d](https://github.com/yldfi/yldfi-rs/commit/ff55e4d074d01d6a6e578bbeae8b098b3d1c3f64))

## [0.1.10](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.1.9...ethcli-mcp-v0.1.10) (2026-02-16)


### Bug Fixes

* address Copilot review feedback on PR [#38](https://github.com/yldfi/yldfi-rs/issues/38) ([79c9900](https://github.com/yldfi/yldfi-rs/commit/79c99002ad070ec849364e4194d68d210f1f633f))
* **mcp:** add missing from_address param to enso_route ([#34](https://github.com/yldfi/yldfi-rs/issues/34)) ([88c4738](https://github.com/yldfi/yldfi-rs/commit/88c473835585bb4c731d5e1c8ee0728dc1766e2f))
* **mcp:** fix ~45 critical parameter mismatches across all MCP tool wrappers ([c1ee10b](https://github.com/yldfi/yldfi-rs/commit/c1ee10bca0ef977bd1a7a9f48387d5fe9f48b5cf)), closes [#36](https://github.com/yldfi/yldfi-rs/issues/36)
* resolve ~45 MCP parameter mismatches + 6 critical CLI bugs ([5d86ba6](https://github.com/yldfi/yldfi-rs/commit/5d86ba6384323977b49ea4c05342f92c5d1489a6))
* resolve ~45 MCP parameter mismatches + 6 critical CLI bugs ([#38](https://github.com/yldfi/yldfi-rs/issues/38)) ([5d86ba6](https://github.com/yldfi/yldfi-rs/commit/5d86ba6384323977b49ea4c05342f92c5d1489a6))

## [0.1.9](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.1.8...ethcli-mcp-v0.1.9) (2026-02-14)


### Bug Fixes

* address Copilot review feedback for merged PRs ([4bec07c](https://github.com/yldfi/yldfi-rs/commit/4bec07cc1974b1ecb841cad2455ebaf7dbb5cf30))
* address Copilot review feedback for merged PRs ([b497355](https://github.com/yldfi/yldfi-rs/commit/b4973555548a5d2dd7fbcd0cdfcdaa90cdd62a58))

## [0.1.8](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.1.7...ethcli-mcp-v0.1.8) (2026-02-14)


### Features

* add multi-chain support and chainlist.org integration ([48c3e09](https://github.com/yldfi/yldfi-rs/commit/48c3e0943105f6680e65ec5743362649165b0f52))

## [0.1.7](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.1.6...ethcli-mcp-v0.1.7) (2026-02-13)


### Features

* add 130+ CLI commands for Alchemy & Moralis, fix formatting ([b580a6e](https://github.com/yldfi/yldfi-rs/commit/b580a6edb67179787771d854bc44dcec5ddfc8c0))
* add 169 MCP tools, fix deserialization bugs across Moralis/CoinGecko/Curve ([92085a1](https://github.com/yldfi/yldfi-rs/commit/92085a1fa7639eb1e2d62f8a0f2a836af264a257))
* add 87 large-effort MCP tools — Curve, CoinGecko, Alchemy, Moralis ([380f7b9](https://github.com/yldfi/yldfi-rs/commit/380f7b9053292570a5e3b3321071d60fc938bcb4))
* add medium-effort API coverage — Tenderly batch, Dune CRUD, CowSwap orders ([5cdcf89](https://github.com/yldfi/yldfi-rs/commit/5cdcf892aab53199aa061021bac41d963be593ce))
* **tenderly:** full VNet integration with Admin RPC and simulation ([dac43e2](https://github.com/yldfi/yldfi-rs/commit/dac43e202028861fcb80474bf3b807560b6722bd))
* **tenderly:** full VNet integration with Admin RPC and simulation ([bb6d849](https://github.com/yldfi/yldfi-rs/commit/bb6d84985bf33a126c71fbcc0176c9605b219a85))


### Bug Fixes

* **ethcli-mcp:** require amount for set_erc20_balance tool ([47e2528](https://github.com/yldfi/yldfi-rs/commit/47e252830b47a8cea0963e3c75d270a9742e2f45))
* resolve clippy warnings for too_many_arguments and useless_format ([68ac6d0](https://github.com/yldfi/yldfi-rs/commit/68ac6d035360d87061507928db95dcaf346648ac))

## [0.1.6](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.1.5...ethcli-mcp-v0.1.6) (2026-02-02)


### Bug Fixes

* **mcp:** pass function signature as positional arg in contract_call ([1a2b72a](https://github.com/yldfi/yldfi-rs/commit/1a2b72a81073b9bdd99874eeb5de65271dc72e59)), closes [#15](https://github.com/yldfi/yldfi-rs/issues/15)

## [0.1.5](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.1.4...ethcli-mcp-v0.1.5) (2026-02-02)


### Features

* **ethcli-mcp:** expose missing CLI parameters for feature parity ([fb85ffe](https://github.com/yldfi/yldfi-rs/commit/fb85ffe9ad6252119de3c65e92b11b1fe26db3d0))

## [0.1.4](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.1.3...ethcli-mcp-v0.1.4) (2026-01-30)


### Features

* **ethcli:** add bytecode analysis and fix MCP bugs ([b74a17c](https://github.com/yldfi/yldfi-rs/commit/b74a17c2c0865fd335506f19fe4711a7c828ac4e))


### Bug Fixes

* resolve clippy warnings ([3dcea82](https://github.com/yldfi/yldfi-rs/commit/3dcea82e8af3dcfe0f077365b90098e88f16a75b))

## [0.1.3](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.1.2...ethcli-mcp-v0.1.3) (2026-01-30)


### Bug Fixes

* update Enso API client for new endpoints ([1c631e9](https://github.com/yldfi/yldfi-rs/commit/1c631e9eacc6d43813cd5d8160f37a0eb27706f1))

## [0.1.2](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.1.1...ethcli-mcp-v0.1.2) (2026-01-29)


### Features

* **ethcli-mcp:** full feature parity with CLI ([1e5f704](https://github.com/yldfi/yldfi-rs/commit/1e5f704892550f5d95ec9d785964b89bd18ac657))


### Bug Fixes

* add clippy allow for too_many_arguments ([926fab1](https://github.com/yldfi/yldfi-rs/commit/926fab171926c54bd88d104daf18f6b60f65db67))

## [0.1.1](https://github.com/yldfi/yldfi-rs/compare/ethcli-mcp-v0.1.0...ethcli-mcp-v0.1.1) (2026-01-29)


### Bug Fixes

* **ethcli-mcp:** prevent data truncation in MCP tool outputs ([12da461](https://github.com/yldfi/yldfi-rs/commit/12da4612be2f9826971498a3c7a0c7a1c475e5f4))

## [0.1.0](https://github.com/yldfi/yldfi-rs/releases/tag/ethcli-mcp-v0.1.0) (Unreleased)

### Features

* Initial release of ethcli-mcp
* MCP server exposing 236 ethcli tools for AI assistants
* Supports all ethcli commands: transaction analysis, account queries, contract operations, ENS, DEX aggregators, oracles, and more
* STDIO transport for integration with Claude Desktop, Claude Code, and other MCP clients
* Automatic config inheritance from ethcli (no separate configuration needed)

### Tool Categories

* **Core**: logs, tx, account, address, contract, token, gas, rpc, ens, sig
* **DeFi**: uniswap, curve, kong/yearn, yields, quote
* **DEX Aggregators**: 1inch, openocean, kyberswap, 0x, cowswap, lifi, velora, enso
* **Oracles**: chainlink, pyth
* **Data Providers**: alchemy, gecko, llama, moralis, dune, dsim, ccxt
* **Security**: goplus, solodit, blacklist
* **Infrastructure**: tenderly, simulate, config, endpoints
