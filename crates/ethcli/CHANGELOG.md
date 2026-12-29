# Changelog

## [0.30.25](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.30.24...ethcli-v0.30.25) (2026-12-29)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * kybr bumped from 0.2.2 to 0.2.3
    * cexm bumped from 0.1.2 to 0.1.3

## [0.30.24](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.30.23...ethcli-v0.30.24) (2026-12-23)


### Features

* **ethcli:** include Curve gauge reward APY in yields ([#365](https://github.com/yldfi/yldfi-rs/issues/365)) ([182d173](https://github.com/yldfi/yldfi-rs/commit/182d17324e513da9e9305a4b8574049d1cf34ef3))

## [0.30.23](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.30.22...ethcli-v0.30.23) (2026-12-15)


### Features

* **ethcli:** optional BLOCKSCOUT_API_KEY for Blockscout's multichain API ([#351](https://github.com/yldfi/yldfi-rs/issues/351)) ([215fe0d](https://github.com/yldfi/yldfi-rs/commit/215fe0db43426806bee655a4c93f2da0e129b4fe))

## [0.30.22](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.30.21...ethcli-v0.30.22) (2026-12-10)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * dllma bumped from 0.3.2 to 0.3.3
    * mrls bumped from 0.3.5 to 0.3.6
    * dnapi bumped from 0.3.3 to 0.3.4
    * cowp bumped from 0.2.3 to 0.2.4
    * zrxswap bumped from 0.2.2 to 0.2.3

## [0.30.21](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.30.20...ethcli-v0.30.21) (2026-11-30)


### Features

* **ethcli:** read pending Safe transactions from the Safe Queue Service ([#342](https://github.com/yldfi/yldfi-rs/issues/342)) ([b29ed6f](https://github.com/yldfi/yldfi-rs/commit/b29ed6ffcee4f05fb415be841adfbc8338062cde))

## [0.30.20](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.30.19...ethcli-v0.30.20) (2026-11-25)


### Bug Fixes

* **ethcli:** hold msg.sender-dependent proxies, detect optimizer-off code, harden explorer fetches ([#338](https://github.com/yldfi/yldfi-rs/issues/338)) ([a10acdd](https://github.com/yldfi/yldfi-rs/commit/a10acddc3637ca54c5d8938dda5ec38f81fddc3d))

## [0.30.19](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.30.18...ethcli-v0.30.19) (2026-11-25)


### Features

* **ethcli:** follow Compound delegators and Aragon app proxies by DELEGATECALL provenance ([#336](https://github.com/yldfi/yldfi-rs/issues/336)) ([cac2113](https://github.com/yldfi/yldfi-rs/commit/cac21135df191068036d4ce2eae94bf5477f432b))

## [0.30.18](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.30.17...ethcli-v0.30.18) (2026-11-24)


### Features

* **ethcli:** confirm proxies before following, EVM bounds and runs bucket in fingerprint ([#334](https://github.com/yldfi/yldfi-rs/issues/334)) ([e863851](https://github.com/yldfi/yldfi-rs/commit/e86385167e5ca642a48f33c965c8f898fda58701))

## [0.30.17](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.30.16...ethcli-v0.30.17) (2026-11-24)


### Features

* **ethcli:** list Uniswap v4 positions in uniswap lp-positions ([#332](https://github.com/yldfi/yldfi-rs/issues/332)) ([c47ef4b](https://github.com/yldfi/yldfi-rs/commit/c47ef4bf6f91d2c75b9938fdc93f5f77fa1425c5))

## [0.30.16](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.30.15...ethcli-v0.30.16) (2026-11-24)


### Bug Fixes

* **ethcli:** keep the skills manifest per machine ([#331](https://github.com/yldfi/yldfi-rs/issues/331)) ([0a027d8](https://github.com/yldfi/yldfi-rs/commit/0a027d8b6f4c85c71a804958f5b8d72bf53dacd8))
* **ethcli:** package the match fixtures the unit tests read ([#328](https://github.com/yldfi/yldfi-rs/issues/328)) ([fbcf18d](https://github.com/yldfi/yldfi-rs/commit/fbcf18d3891e0884c716584521225b3e8fee7aed))

## [0.30.15](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.30.14...ethcli-v0.30.15) (2026-11-24)


### Features

* **ethcli:** ship agent skills in the binary ([#327](https://github.com/yldfi/yldfi-rs/issues/327)) ([a0033b3](https://github.com/yldfi/yldfi-rs/commit/a0033b3db10e39877ed9c983f3573599b5e5f680))

## [0.30.14](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.30.13...ethcli-v0.30.14) (2026-11-24)


### Features

* **ethcli:** calls second pass recovers facts lost to value caps ([#325](https://github.com/yldfi/yldfi-rs/issues/325)) ([55c5405](https://github.com/yldfi/yldfi-rs/commit/55c5405017d2420f8b58ac38a953cab81ca81994))
* **ethcli:** follow clones with immutable args to the implementation ([#323](https://github.com/yldfi/yldfi-rs/issues/323)) ([2849289](https://github.com/yldfi/yldfi-rs/commit/2849289471fb7f6598d6be4c05a3959c6656b80b))


### Performance Improvements

* **ethcli:** batch Uniswap LP valuation reads through Multicall3 ([#324](https://github.com/yldfi/yldfi-rs/issues/324)) ([4b6f196](https://github.com/yldfi/yldfi-rs/commit/4b6f19612698a6884964f59380b9339e565d54f0))

## [0.30.13](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.30.12...ethcli-v0.30.13) (2026-11-24)


### Features

* **ethcli:** match --diff, optimizer runs hint, fallback-only executors ([#320](https://github.com/yldfi/yldfi-rs/issues/320)) ([e7487ca](https://github.com/yldfi/yldfi-rs/commit/e7487ca50652476eeebcfe11d6a3b810f5a9312b))

## [0.30.12](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.30.11...ethcli-v0.30.12) (2026-11-23)


### Bug Fixes

* **ethcli:** do not name data bytes after a halt as dropped guards ([#318](https://github.com/yldfi/yldfi-rs/issues/318)) ([d1ccd0e](https://github.com/yldfi/yldfi-rs/commit/d1ccd0e2aee43146e28a0b3036a78fb007c16395))

## [0.30.11](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.30.10...ethcli-v0.30.11) (2026-11-23)


### Bug Fixes

* **ethcli:** upgrade picks the highest published release ([#315](https://github.com/yldfi/yldfi-rs/issues/315)) ([ee213e3](https://github.com/yldfi/yldfi-rs/commit/ee213e317fb0dedf580ff610998783982f985fe5))

## [0.30.10](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.30.9...ethcli-v0.30.10) (2026-11-23)


### Features

* **ethcli:** contract calls, inferred bytecode facts and verified twins ([#312](https://github.com/yldfi/yldfi-rs/issues/312)) ([b4a2205](https://github.com/yldfi/yldfi-rs/commit/b4a2205f69066b80dcb64c3ce8ba33f040bb7192))
* **ethcli:** contract decompile, fingerprint and match for unverified contracts ([#311](https://github.com/yldfi/yldfi-rs/issues/311)) ([b95ece2](https://github.com/yldfi/yldfi-rs/commit/b95ece2a2a0f5e9fb82a32f2f465ce71aa58aff0))

## [0.30.9](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.30.8...ethcli-v0.30.9) (2026-11-23)


### Features

* **ethcli:** --fields projection and JSON error objects (CLI and MCP) ([#304](https://github.com/yldfi/yldfi-rs/issues/304)) ([557ee4b](https://github.com/yldfi/yldfi-rs/commit/557ee4bc9a8ce9fe904fa65351cafef465bba8d8))
* **ethcli:** account approvals with amount at risk ([#307](https://github.com/yldfi/yldfi-rs/issues/307)) ([4f5a82c](https://github.com/yldfi/yldfi-rs/commit/4f5a82c63ac38b9734cacb9bbd1599b4ef95dbe5))
* **ethcli:** contract storage reads variables by name from the storage layout ([#303](https://github.com/yldfi/yldfi-rs/issues/303)) ([324aa3c](https://github.com/yldfi/yldfi-rs/commit/324aa3c65e4a0f181dbcafe6f4c46d3685610601))
* **ethcli:** L2 fees split into execution and L1 data fee ([#306](https://github.com/yldfi/yldfi-rs/issues/306)) ([c0c39c8](https://github.com/yldfi/yldfi-rs/commit/c0c39c8e3452ab98c65702b72cbafb75a5f83bcc))
* **ethcli:** on-chain Uniswap LP position valuation (v2, v3, v4) ([#309](https://github.com/yldfi/yldfi-rs/issues/309)) ([6f4337c](https://github.com/yldfi/yldfi-rs/commit/6f4337cb256b5e5bc439fe3585c02711cf8e1ce2))
* **ethcli:** read-only safe info, queue, tx and history ([#302](https://github.com/yldfi/yldfi-rs/issues/302)) ([f08a123](https://github.com/yldfi/yldfi-rs/commit/f08a123f7eb312d12459ea0b796f777817b6f7d2))
* **ethcli:** rpc find-change, the block where a value changed ([#305](https://github.com/yldfi/yldfi-rs/issues/305)) ([c2f25f3](https://github.com/yldfi/yldfi-rs/commit/c2f25f362b10d9b272c185d26db3a93179b3434d))
* Moralis active-chains filter and lighter dev builds ([#308](https://github.com/yldfi/yldfi-rs/issues/308)) ([96c31b2](https://github.com/yldfi/yldfi-rs/commit/96c31b21bbcdaf754a6410417b14596a7197d962))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * mrls bumped from 0.3.4 to 0.3.5

## [0.30.8](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.30.7...ethcli-v0.30.8) (2026-11-23)


### Features

* **ethcli:** contract source --list, --function, --grep and --file ([#297](https://github.com/yldfi/yldfi-rs/issues/297)) ([3a2e6b7](https://github.com/yldfi/yldfi-rs/commit/3a2e6b7d1dd3c7cf595a6942bde1ed3e85e53e98))
* **ethcli:** fall back to Sourcify and Blockscout for ABI and source ([#298](https://github.com/yldfi/yldfi-rs/issues/298)) ([d9607ce](https://github.com/yldfi/yldfi-rs/commit/d9607ce8973466b873949c7d2cdc0c7e83b14d66))
* **ethcli:** price --at for historical prices ([#299](https://github.com/yldfi/yldfi-rs/issues/299)) ([edcc67c](https://github.com/yldfi/yldfi-rs/commit/edcc67cce5574c1acff498d73c71d32a9a0acc09))

## [0.30.7](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.30.6...ethcli-v0.30.7) (2026-11-18)


### Features

* **ethcli:** --csv on account txs, internal-txs, erc20 and rpc multicall ([#290](https://github.com/yldfi/yldfi-rs/issues/290)) ([8bd0928](https://github.com/yldfi/yldfi-rs/commit/8bd0928ac894dec728b634f443c09b16b8cd289b))

## [0.30.6](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.30.5...ethcli-v0.30.6) (2026-11-18)


### Features

* **ethcli:** account --all paging, funded-by and labels ([#285](https://github.com/yldfi/yldfi-rs/issues/285)) ([8b6468f](https://github.com/yldfi/yldfi-rs/commit/8b6468fab3c500609ddc8b3e3ea5b79d75cd22b4))
* **ethcli:** tx --graph draws who paid whom as a Mermaid flowchart ([#287](https://github.com/yldfi/yldfi-rs/issues/287)) ([2ba2cec](https://github.com/yldfi/yldfi-rs/commit/2ba2cec3a7379ab04703205a7e7f894aa76a390b))

## [0.30.5](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.30.4...ethcli-v0.30.5) (2026-11-18)


### Features

* **ethcli:** fee, net balance changes, block time and revert reason in tx ([#282](https://github.com/yldfi/yldfi-rs/issues/282)) ([5405361](https://github.com/yldfi/yldfi-rs/commit/54053612b2d9ad97c7a91f467c177e4725e5e5fc))


### Bug Fixes

* **ethcli:** a quote source that does not cover a swap is not a failure ([#281](https://github.com/yldfi/yldfi-rs/issues/281)) ([d55b577](https://github.com/yldfi/yldfi-rs/commit/d55b5770bae073244ccb356ef93786585b87ff3d))
* **ethcli:** make tx balance changes right for native-token swaps ([#284](https://github.com/yldfi/yldfi-rs/issues/284)) ([081bb0e](https://github.com/yldfi/yldfi-rs/commit/081bb0ebd3313dab61ebaf4382fb285ed92c711c))

## [0.30.4](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.30.3...ethcli-v0.30.4) (2026-11-18)


### Features

* **ethcli:** add contract inspect, a one-call overview of an address ([#279](https://github.com/yldfi/yldfi-rs/issues/279)) ([1739375](https://github.com/yldfi/yldfi-rs/commit/1739375828f12fb07eb89fb9fd072733c1ec0613))

## [0.30.3](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.30.2...ethcli-v0.30.3) (2026-11-18)


### Features

* **ethcli:** add prop AMM quotes as a conditional quote source (new pamm crate) ([#275](https://github.com/yldfi/yldfi-rs/issues/275)) ([e4cddba](https://github.com/yldfi/yldfi-rs/commit/e4cddba7811ab8355c31b4e18c4504bc9249fd75))
* **ethcli:** decode revert reasons in rpc call, contract call and rpc multicall ([#274](https://github.com/yldfi/yldfi-rs/issues/274)) ([4f20ec8](https://github.com/yldfi/yldfi-rs/commit/4f20ec8e5c8a77b72bc39331243269f5e8834956))

## [0.30.2](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.30.1...ethcli-v0.30.2) (2026-11-18)


### Features

* **ethcli:** accept a date, timestamp or age for --block, and add rpc block-at ([#272](https://github.com/yldfi/yldfi-rs/issues/272)) ([8c33565](https://github.com/yldfi/yldfi-rs/commit/8c33565e56b3e2f0264e59886711f228c6660bdc))


### Bug Fixes

* **ethcli:** honour -o ndjson in account commands and add tx --rpc-url ([#270](https://github.com/yldfi/yldfi-rs/issues/270)) ([c6c21a1](https://github.com/yldfi/yldfi-rs/commit/c6c21a1f2aa7825e9c3b6fb16b5f78f03737603e))
* **ethcli:** prefer a firm quote on an exact tie; summarise web-page errors ([#271](https://github.com/yldfi/yldfi-rs/issues/271)) ([c3722eb](https://github.com/yldfi/yldfi-rs/commit/c3722eb9441f8dadd46480e10d86e02eea3ee5b1))

## [0.30.1](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.30.0...ethcli-v0.30.1) (2026-11-18)


### Features

* **ethcli:** add Velora Delta as a quote source ([#269](https://github.com/yldfi/yldfi-rs/issues/269)) ([e7b3503](https://github.com/yldfi/yldfi-rs/commit/e7b35037f964c8484086feee7a4ef038993153eb))
* **ethcli:** JSON output for rpc and contract call, rpc tx and balance, --json on every command ([#266](https://github.com/yldfi/yldfi-rs/issues/266)) ([bae900c](https://github.com/yldfi/yldfi-rs/commit/bae900ca806c2387b029f6368091bc329dbf6d42))
* **ethcli:** rpc multicall for batched and time-series reads ([#267](https://github.com/yldfi/yldfi-rs/issues/267)) ([7970e18](https://github.com/yldfi/yldfi-rs/commit/7970e182bb714474f8754d6879b50b1be12d3e2b))
* **ethcli:** say why a source returned no quote, and report LI.FI's fee ([#265](https://github.com/yldfi/yldfi-rs/issues/265)) ([0bbd22e](https://github.com/yldfi/yldfi-rs/commit/0bbd22eb6ffc8f4c49ad352716fc86502012789f))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * vlra bumped from 0.2.2 to 0.2.3

## [0.30.0](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.29.7...ethcli-v0.30.0) (2026-11-17)


### ⚠ BREAKING CHANGES

* **oinch:** `oinch::ProtocolInfo` lost its token address fields and the `protocols` response field changed type. Code that reads the route must use `RouteStep`/`RouteHop`, or `protocol_names()` for the names alone.

### Features

* **ethcli:** placeholder sender, outlier flags and Velora decimals for swap quotes ([#262](https://github.com/yldfi/yldfi-rs/issues/262)) ([3d1bd6f](https://github.com/yldfi/yldfi-rs/commit/3d1bd6f1499fec8e9a1e80c12d15bb751e10cebd))
* **oinch:** use Swap API v6.1 ([#261](https://github.com/yldfi/yldfi-rs/issues/261)) ([89168a2](https://github.com/yldfi/yldfi-rs/commit/89168a2d8df9a496a85673eb03b0877c6bc5461c))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * oinch bumped from 0.2.1 to 0.3.0

## [0.29.7](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.29.6...ethcli-v0.29.7) (2026-11-17)


### Bug Fixes

* **ethcli:** resolve token symbols in open-ocean commands ([#259](https://github.com/yldfi/yldfi-rs/issues/259)) ([0b8dd58](https://github.com/yldfi/yldfi-rs/commit/0b8dd5860a7ee042067753c856981e03851781da))
* replace unmaintained chrono with time in cexm and ethcli ([#256](https://github.com/yldfi/yldfi-rs/issues/256)) ([113e640](https://github.com/yldfi/yldfi-rs/commit/113e64014957808f9fd4e6df612397553d3ab7ed))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * dllma bumped from 0.3.1 to 0.3.2
    * dnapi bumped from 0.3.2 to 0.3.3
    * tndrly bumped from 0.5.2 to 0.5.3
    * lfi bumped from 0.3.2 to 0.4.0
    * cexm bumped from 0.1.1 to 0.1.2

## [0.29.6](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.29.5...ethcli-v0.29.6) (2026-11-16)


### Features

* **ethcli:** add gecko RWA/wallet/news, llama yields v2 and moralis insight commands ([#247](https://github.com/yldfi/yldfi-rs/issues/247)) ([57dbc2e](https://github.com/yldfi/yldfi-rs/commit/57dbc2e06325c90243e7221660ac20ee649b686d))
* **ethcli:** expose new LI.FI, CoW, Enso, 0x, Kyber, Velora and Pyth endpoints ([#245](https://github.com/yldfi/yldfi-rs/issues/245)) ([bd7a507](https://github.com/yldfi/yldfi-rs/commit/bd7a5076731632ac8ebf22f43c84375e3962333e))

## [0.29.5](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.29.4...ethcli-v0.29.5) (2026-11-16)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * cgko bumped from 0.3.0 to 0.3.1
    * dllma bumped from 0.3.0 to 0.3.1
    * mrls bumped from 0.3.3 to 0.3.4
    * pythc bumped from 0.2.2 to 0.2.3
    * cowp bumped from 0.2.2 to 0.2.3
    * kybr bumped from 0.2.1 to 0.2.2
    * zrxswap bumped from 0.2.1 to 0.2.2
    * lfi bumped from 0.3.1 to 0.3.2
    * vlra bumped from 0.2.1 to 0.2.2
    * ensof bumped from 0.2.2 to 0.2.3

## [0.29.4](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.29.3...ethcli-v0.29.4) (2026-11-16)


### Bug Fixes

* **ethcli:** describe llama coins chart --span as a point count ([#222](https://github.com/yldfi/yldfi-rs/issues/222)) ([f64a6a5](https://github.com/yldfi/yldfi-rs/commit/f64a6a5f658a878d5a58b919366617a18228a875))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * alcmy bumped from 0.4.0 to 0.4.1
    * dllma bumped from 0.2.2 to 0.3.0
    * mrls bumped from 0.3.2 to 0.3.3
    * lfi bumped from 0.3.0 to 0.3.1
    * ensof bumped from 0.2.1 to 0.2.2

## [0.29.3](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.29.2...ethcli-v0.29.3) (2026-11-14)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * cgko bumped from 0.2.2 to 0.3.0
    * crv bumped from 0.2.2 to 0.2.3

## [0.29.2](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.29.1...ethcli-v0.29.2) (2026-11-11)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * tndrly bumped from 0.5.1 to 0.5.2

## [0.29.1](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.29.0...ethcli-v0.29.1) (2026-11-09)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * alcmy bumped from 0.3.1 to 0.4.0

## [0.29.0](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.28.2...ethcli-v0.29.0) (2026-11-09)


### ⚠ BREAKING CHANGES

* **ethcli:** `ConfigFile` has a new (hidden) field, `loaded`, so struct literals need `..ConfigFile::default()`.
* **ethcli:** `endpoints add` now exits non-zero when it can't reach the endpoint (it used to exit 0 without adding it). Scripts that relied on exit 0 should check the result or pass `--no-optimize`.

### Bug Fixes

* **ethcli-mcp:** give endpoints optimize room to finish and save as it goes ([#201](https://github.com/yldfi/yldfi-rs/issues/201)) ([debef3d](https://github.com/yldfi/yldfi-rs/commit/debef3de9072d7413f6a4ad35c48ac587b1c21b9))
* **ethcli:** config saves write only this process's changes ([#200](https://github.com/yldfi/yldfi-rs/issues/200)) ([b4f7ff8](https://github.com/yldfi/yldfi-rs/commit/b4f7ff84546b0ae345177553ca294fe88626d896))
* **ethcli:** exit non-zero when endpoints add can't reach the endpoint ([#208](https://github.com/yldfi/yldfi-rs/issues/208)) ([26aef73](https://github.com/yldfi/yldfi-rs/commit/26aef73f6c812a953fea76e82358a77715aaa943))
* **ethcli:** send one probe to a recovering endpoint, not every request ([#202](https://github.com/yldfi/yldfi-rs/issues/202)) ([aa563e5](https://github.com/yldfi/yldfi-rs/commit/aa563e5029722f309322b90a26fe0ed40d5635df))


### Performance Improvements

* **ethcli:** run simulate signature lookups and blacklist scan calls concurrently ([#206](https://github.com/yldfi/yldfi-rs/issues/206)) ([cd7bfc7](https://github.com/yldfi/yldfi-rs/commit/cd7bfc786843e429806a91be4d85505e955449a9))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * dnapi bumped from 0.3.1 to 0.3.2
    * cowp bumped from 0.2.1 to 0.2.2
    * lfi bumped from 0.2.1 to 0.3.0

## [0.28.2](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.28.1...ethcli-v0.28.2) (2026-11-09)


### Bug Fixes

* **ethcli:** a contract revert in pool.call doesn't count against the endpoint ([#197](https://github.com/yldfi/yldfi-rs/issues/197)) ([b09c378](https://github.com/yldfi/yldfi-rs/commit/b09c37806163db8863638b5247805d6322f771fe))
* **ethcli:** lock and write the address book, blacklist and caches atomically ([#195](https://github.com/yldfi/yldfi-rs/issues/195)) ([7b52ea8](https://github.com/yldfi/yldfi-rs/commit/7b52ea8ccf56422a8b326fd1d799fe9d355783c1))
* **ethcli:** logs --resume no longer duplicates rows after a crash ([#196](https://github.com/yldfi/yldfi-rs/issues/196)) ([654b39e](https://github.com/yldfi/yldfi-rs/commit/654b39e5863cdab0a4d52f68bc26c384d801cd0d))


### Performance Improvements

* **ethcli:** token metadata in one Multicall3 call instead of three Etherscan calls ([#194](https://github.com/yldfi/yldfi-rs/issues/194)) ([c03dd88](https://github.com/yldfi/yldfi-rs/commit/c03dd880ab0155b49fc538c8f118546cf99400fd))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * alcmy bumped from 0.3.0 to 0.3.1
    * cgko bumped from 0.2.1 to 0.2.2
    * dllma bumped from 0.2.1 to 0.2.2
    * mrls bumped from 0.3.1 to 0.3.2
    * dnapi bumped from 0.3.0 to 0.3.1
    * crv bumped from 0.2.1 to 0.2.2
    * pythc bumped from 0.2.1 to 0.2.2
    * tndrly bumped from 0.5.0 to 0.5.1
    * yldfi-common bumped from 0.1.6 to 0.1.7
    * openoc bumped from 0.2.0 to 0.2.1
    * cowp bumped from 0.2.0 to 0.2.1
    * kybr bumped from 0.2.0 to 0.2.1
    * zrxswap bumped from 0.2.0 to 0.2.1
    * oinch bumped from 0.2.0 to 0.2.1
    * lfi bumped from 0.2.0 to 0.2.1
    * vlra bumped from 0.2.0 to 0.2.1
    * ensof bumped from 0.2.0 to 0.2.1
    * unswp bumped from 0.1.7 to 0.1.8
    * ykong bumped from 0.1.6 to 0.1.7
    * gplus bumped from 0.2.0 to 0.2.1
    * cexm bumped from 0.1.0 to 0.1.1

## [0.28.1](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.28.0...ethcli-v0.28.1) (2026-11-09)


### Features

* **ethcli:** moralis token price --block and llama coins historical --search-width ([#191](https://github.com/yldfi/yldfi-rs/issues/191)) ([93de870](https://github.com/yldfi/yldfi-rs/commit/93de8708cb0cb6f23996b3ae1560a2201537d6c3))


### Bug Fixes

* **cgko:** send keyless onchain requests to GeckoTerminal's free API ([#190](https://github.com/yldfi/yldfi-rs/issues/190)) ([ba861c4](https://github.com/yldfi/yldfi-rs/commit/ba861c4f339095fa65a2216e23df25b3a3b42d71))
* **ethcli:** price --lp values Curve LPs on-chain, with the indexer as a check ([#189](https://github.com/yldfi/yldfi-rs/issues/189)) ([dac31ff](https://github.com/yldfi/yldfi-rs/commit/dac31ff2413a9d910eb639833bcd845e23898448))
* **ethcli:** simulate fails over when a node lacks the history ([#187](https://github.com/yldfi/yldfi-rs/issues/187)) ([91f4106](https://github.com/yldfi/yldfi-rs/commit/91f41061f7e7d1c6283367a5c2fac02434b5de15))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * cgko bumped from 0.2.0 to 0.2.1
    * mrls bumped from 0.3.0 to 0.3.1

## [0.28.0](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.27.1...ethcli-v0.28.0) (2026-11-05)


### ⚠ BREAKING CHANGES

* **ethcli:** `logs --rpc` and `--rpc-file` no longer fall back to endpoints from the config file. Use `--add-rpc` to add to the pool.

### Bug Fixes

* **ethcli:** make logs --rpc and --rpc-file use only those endpoints ([#183](https://github.com/yldfi/yldfi-rs/issues/183)) ([b0ed4c4](https://github.com/yldfi/yldfi-rs/commit/b0ed4c43bc3b052d800f782d9cb2328d78c70cfc))

## [0.27.1](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.27.0...ethcli-v0.27.1) (2026-11-05)


### Bug Fixes

* **ethcli:** accept return types in contract call signatures ([#180](https://github.com/yldfi/yldfi-rs/issues/180)) ([1a339a6](https://github.com/yldfi/yldfi-rs/commit/1a339a6662124593f783b73ba4562ac4999e11ab))

## [0.27.0](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.26.0...ethcli-v0.27.0) (2026-11-05)


### ⚠ BREAKING CHANGES

* **ethcli:** `ethcli logs` exits 1 when any chunk fails. Pass --allow-partial for the previous behaviour.

### Bug Fixes

* **ethcli:** stop logs reporting failures as empty or complete results ([#178](https://github.com/yldfi/yldfi-rs/issues/178)) ([f3f7db3](https://github.com/yldfi/yldfi-rs/commit/f3f7db3467820d66d3529d1904a7d843e37e97a6))

## [0.26.0](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.25.4...ethcli-v0.26.0) (2026-11-05)


### ⚠ BREAKING CHANGES

* **ethcli:** the MCP tools `ccxt_*` are now `cex_*`, and `price` source labels such as `ccxt-okx` are now `cex-okx`.
* **ethcli:** `ethcli chainlink price` JSON output and the `chainlink_price` MCP tool now return `round_id` as a string instead of a number.

### Features

* **ethcli:** rename ccxt to cex now that it uses cexm ([#173](https://github.com/yldfi/yldfi-rs/issues/173)) ([00cd166](https://github.com/yldfi/yldfi-rs/commit/00cd166d9fc6d5948fad7f1e29d4284c429607d3))


### Bug Fixes

* **ethcli:** decode events and calldata with dynamic types ([#174](https://github.com/yldfi/yldfi-rs/issues/174)) ([209177c](https://github.com/yldfi/yldfi-rs/commit/209177cb2c84681fadb01cffbc1a76af6d1923d0))
* **ethcli:** refuse logs --resume with a checkpoint but no data ([#169](https://github.com/yldfi/yldfi-rs/issues/169)) ([e8c6d2e](https://github.com/yldfi/yldfi-rs/commit/e8c6d2e6faf0aa2ee208563d4c153afaef493b1e))
* **ethcli:** reject bad input and report failures instead of hiding them ([#175](https://github.com/yldfi/yldfi-rs/issues/175)) ([d537640](https://github.com/yldfi/yldfi-rs/commit/d53764061f7d46d87cc837039d7c546f017c4d0d))
* **ethcli:** return Chainlink round_id as a JSON string ([#171](https://github.com/yldfi/yldfi-rs/issues/171)) ([7d6541b](https://github.com/yldfi/yldfi-rs/commit/7d6541bf9a2fa6a828df22dcd85092b1feaf0844))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * crv bumped from 0.2.0 to 0.2.1

## [0.25.4](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.25.3...ethcli-v0.25.4) (2026-11-05)


### Bug Fixes

* **ethcli:** ignore implausible APYs in yields totals ([#167](https://github.com/yldfi/yldfi-rs/issues/167)) ([e3f4761](https://github.com/yldfi/yldfi-rs/commit/e3f4761216fe64291dd937f55d72f2fe5276bca1))
* **ethcli:** refuse logs --resume when it would duplicate rows ([#166](https://github.com/yldfi/yldfi-rs/issues/166)) ([765d0ca](https://github.com/yldfi/yldfi-rs/commit/765d0ca66f203014389d120c4c57ef59a3b12008))

## [0.25.3](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.25.2...ethcli-v0.25.3) (2026-11-04)


### Bug Fixes

* **ethcli:** make the DefiLlama yields shutdown clear to users ([#160](https://github.com/yldfi/yldfi-rs/issues/160)) ([188d5af](https://github.com/yldfi/yldfi-rs/commit/188d5af9add06a924a76ae1da47f9567b6f1c993))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * dllma bumped from 0.2.0 to 0.2.1

## [0.25.2](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.25.1...ethcli-v0.25.2) (2026-11-04)


### Bug Fixes

* **ethcli:** keep unknown RPC endpoints as failover candidates ([#158](https://github.com/yldfi/yldfi-rs/issues/158)) ([7edc868](https://github.com/yldfi/yldfi-rs/commit/7edc868b81ad491df9773cad03dc5842baac09d7))

## [0.25.1](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.25.0...ethcli-v0.25.1) (2026-11-04)


### Bug Fixes

* declare the real minimum Rust versions for ethcli and ethcli-mcp ([#155](https://github.com/yldfi/yldfi-rs/issues/155)) ([efb58fa](https://github.com/yldfi/yldfi-rs/commit/efb58fa5ca68fdd181659eb915f041226d2f5eeb))

## [0.25.0](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.24.0...ethcli-v0.25.0) (2026-11-04)


### ⚠ BREAKING CHANGES

* `ethcli ccxt` drops the `--testnet` flag, and ticker and order book JSON `timestamp` is null when the venue doesn't report one (Binance order books, Kraken).

### Features

* add cexm exchange market data crate; replace ccxt-rust in ethcli ([#148](https://github.com/yldfi/yldfi-rs/issues/148)) ([d994d3e](https://github.com/yldfi/yldfi-rs/commit/d994d3eb6c4dc9bf03379e9ee315de3ba6c1c1d0))


### Bug Fixes

* **ethcli:** load config from a read-only directory; clear cargo-deny advisories; spec-check review ([#147](https://github.com/yldfi/yldfi-rs/issues/147)) ([7ec896e](https://github.com/yldfi/yldfi-rs/commit/7ec896e92cbe5f6b14817a3c448f4f652a0795a3))

## [0.24.0](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.23.6...ethcli-v0.24.0) (2026-10-21)


### Features

* **ethcli:** dune query execute --params ([29dbef4](https://github.com/yldfi/yldfi-rs/commit/29dbef47acc42ee45b8cf957511b4791c6ab4868))
* **ethcli:** ENS wildcard resolution and CCIP-read ([22131b9](https://github.com/yldfi/yldfi-rs/commit/22131b90feeeeec801c43d4deda84ac6eb0a2173))


### Bug Fixes

* **alcmy:** match Gas Manager, Solana DAS, Signer, portfolio and trace shapes ([756bb2c](https://github.com/yldfi/yldfi-rs/commit/756bb2cbb6dad59a16b74e7e869ed67c08842ae8))
* **alcmy:** match Notify, NFT and debug shapes; strip URLs from errors ([6714db9](https://github.com/yldfi/yldfi-rs/commit/6714db97ae98c2e9a274f75edf80c5d60da332fc))
* **cowp:** accept bare-string order UID and page owner orders ([01159f4](https://github.com/yldfi/yldfi-rs/commit/01159f40fde07768c81bfcff6a876768142e36d0))
* **cowp:** onchainOrder, optional quote from, ethsign ([8aace42](https://github.com/yldfi/yldfi-rs/commit/8aace425eaac6848d31df35cf5facbc81ce8e3d9))
* **dnapi:** pipeline and query-list types, results options, cancel on timeout ([ef2d682](https://github.com/yldfi/yldfi-rs/commit/ef2d6821f9c15450f5c10486c94f929d80ddd71e))
* **dnapi:** send sql, insert CSV/NDJSON, handle partial results ([38720cb](https://github.com/yldfi/yldfi-rs/commit/38720cb32d236205327abea489dcfbe24f117934))
* **ethcli-mcp:** annotate tools, redact errors, fix tool argv gaps ([89afed5](https://github.com/yldfi/yldfi-rs/commit/89afed500a4e0ebe2541a25dd911aaeb4425dc1e))
* **ethcli-mcp:** close subprocess stdin, block flag injection, gate side effects ([84a3c34](https://github.com/yldfi/yldfi-rs/commit/84a3c344cdb61ad5091f89a9aa867e33886f1e27))
* **ethcli:** 1inch --fee is a percent (0-3), not basis points ([4d5a894](https://github.com/yldfi/yldfi-rs/commit/4d5a89485ce69d879772f40791137ee1a6bc1bef))
* **ethcli:** abort self-update when the listed checksum can't be fetched ([3033883](https://github.com/yldfi/yldfi-rs/commit/30338830d69ab14cfad481f8fd3839daf12f4cf9))
* **ethcli:** accept decimal block numbers in alchemy debug commands ([c0c478d](https://github.com/yldfi/yldfi-rs/commit/c0c478dce9dab877b21a76a35700fea4ec48c6e6))
* **ethcli:** accept ENS names and labels in all account commands ([5a5b5f2](https://github.com/yldfi/yldfi-rs/commit/5a5b5f2c0d3fe0d943a9c138b0bf17fae6612bc6))
* **ethcli:** accept only global-unicast IPv6 for CCIP gateways ([52f1a81](https://github.com/yldfi/yldfi-rs/commit/52f1a81bedfd6eb9b20b0a6e6a280bd93dda8e3a))
* **ethcli:** accept the documented quote source names ([c27a464](https://github.com/yldfi/yldfi-rs/commit/c27a4642091e1a0ca3e2c150508c4fd27ea4c201))
* **ethcli:** alchemy commands use [alchemy] default_network ([67e73de](https://github.com/yldfi/yldfi-rs/commit/67e73de5396a936a7ade747aee46adac859fc383))
* **ethcli:** Alchemy portfolio rows get real metadata and chain names ([04a79f0](https://github.com/yldfi/yldfi-rs/commit/04a79f0f0748406000a01954dc33cd7bc09f8fc6))
* **ethcli:** alerts update keeps the target; --with-metadata can be false ([661676f](https://github.com/yldfi/yldfi-rs/commit/661676f1f58827c65ccde98d5744a8f4d9d04d8f))
* **ethcli:** blacklist scan rejects an unknown chain instead of using mainnet ([e028e1a](https://github.com/yldfi/yldfi-rs/commit/e028e1a4ccbcacc8574b152430b885675bbba323))
* **ethcli:** bound string lengths decoded from multicall results ([38b9272](https://github.com/yldfi/yldfi-rs/commit/38b927218b325421ddba3b6138fd36c74c79adca))
* **ethcli:** bytecode security scan resumes after INVALID at the next JUMPDEST ([8df0d2a](https://github.com/yldfi/yldfi-rs/commit/8df0d2a67d26780af4297e48d154d7eb9cd49612))
* **ethcli:** bytes32 isn't a complex arg; say --skip-validation does nothing ([2983d1a](https://github.com/yldfi/yldfi-rs/commit/2983d1a7f5b7079f20bee2d9afdcbbee1ebc37c3))
* **ethcli:** canonicalise signatures in cast sig and cast topic ([5adea58](https://github.com/yldfi/yldfi-rs/commit/5adea58815d4933e314e7ffdbcfaea79357db5fe))
* **ethcli:** ccxt compare queries exchanges in parallel and reports failures ([28e59a7](https://github.com/yldfi/yldfi-rs/commit/28e59a72a8c5bd714f3a33a14adcd8036ae55ea3))
* **ethcli:** ccxt tickers reports failures; account erc20 shows token units ([86287fb](https://github.com/yldfi/yldfi-rs/commit/86287fb602b1b97ad5e3cd2b0e5a423b1b72db48))
* **ethcli:** Chainlink quote handling, L2-only symbols and NoFeed exit ([42e50c2](https://github.com/yldfi/yldfi-rs/commit/42e50c257a4665d932e781f218a1b694a645af7d))
* **ethcli:** CoinGecko and DefiLlama platform ids for more chains ([06c3e49](https://github.com/yldfi/yldfi-rs/commit/06c3e49d3f135c26f9aa9a4594861ed5f562bd65))
* **ethcli:** compute best_source; read the Curve LP OHLC close by name ([a3f7c0a](https://github.com/yldfi/yldfi-rs/commit/a3f7c0a082601a8aa06d3cce5af90930a78caa95))
* **ethcli:** coordinate config writes on a stable lock file ([f509e65](https://github.com/yldfi/yldfi-rs/commit/f509e652a42c33c952513680f95919b20750a4af))
* **ethcli:** correct topic0 and indexed params for ABI-resolved events ([90e6a9f](https://github.com/yldfi/yldfi-rs/commit/90e6a9fe170adc0197c60dd63dfcbaca6f44f7e4))
* **ethcli:** correct tx topic0 constants and a malformed Convex address ([cc71cb5](https://github.com/yldfi/yldfi-rs/commit/cc71cb517811565b36b6780da3d15301bef219f7))
* **ethcli:** CSV escapes only text; SQLite adds columns to reused tables ([69a4e4c](https://github.com/yldfi/yldfi-rs/commit/69a4e4c08e6144e0fee1ade5f823e63beed81b76))
* **ethcli:** decode logs matched by topic-hash -e filters ([612172e](https://github.com/yldfi/yldfi-rs/commit/612172ed768cef278dfe4976faac3927daebe773))
* **ethcli:** delete every page of VNets with tenderly vnets delete --all ([d1cbb57](https://github.com/yldfi/yldfi-rs/commit/d1cbb5700077c4e26c514b21d82a838e13f5fad4))
* **ethcli:** don't overwrite an unparsable config in chainlist add ([786e117](https://github.com/yldfi/yldfi-rs/commit/786e117c85c413a05428a4782ee0518a910a770f))
* **ethcli:** don't panic on malformed trace calldata; drop dead cache.rs ([35e8791](https://github.com/yldfi/yldfi-rs/commit/35e87917ad01dc570f967c38fb98fee49d9ad17f))
* **ethcli:** don't report a 10,000-block range limit that was never found ([e3ad364](https://github.com/yldfi/yldfi-rs/commit/e3ad364b538a46108332bf436cc399a383d30311))
* **ethcli:** don't require Etherscan for RPC-only gas and contract work ([c46627f](https://github.com/yldfi/yldfi-rs/commit/c46627fa25765e7498fbc238f6c6cb57eb564299))
* **ethcli:** endpoints health probes concurrently and never substitutes localhost ([545d323](https://github.com/yldfi/yldfi-rs/commit/545d3237c05e33f991dd7d02444e84d31385dc84))
* **ethcli:** endpoints optimize keeps user settings and reports mismatches ([82f7dbf](https://github.com/yldfi/yldfi-rs/commit/82f7dbfd688e70ba2fc20c233fb4ab476a9f89ad))
* **ethcli:** ERC-721 transfers and canonical event signatures in tx analysis ([9c3ab9f](https://github.com/yldfi/yldfi-rs/commit/9c3ab9f9b7ab4fc22d90366d35506415e32085b7))
* **ethcli:** fail over between endpoints for ENS commands ([a5f0dde](https://github.com/yldfi/yldfi-rs/commit/a5f0ddef50b6d24acf562e4198ba8d470c3635b3))
* **ethcli:** give the KongVault price source a nested budget that fits ([d158953](https://github.com/yldfi/yldfi-rs/commit/d15895332d16631245d48b4bee90a10946622eea))
* **ethcli:** honour [proxy] enabled for RPC and refuse unsupported proxy modes ([3c2d0b4](https://github.com/yldfi/yldfi-rs/commit/3c2d0b49b27b42d732b49ce22ecaa810349f288c))
* **ethcli:** keep earlier results when resuming logs into a file ([1b4bdac](https://github.com/yldfi/yldfi-rs/commit/1b4bdac2871e01fba2fa05b576753b0b54269210))
* **ethcli:** keep logs checkpoints in step with the output ([c472329](https://github.com/yldfi/yldfi-rs/commit/c472329a3712bde5659f4418137a925082a3e971))
* **ethcli:** keep signature cache clears when saves merge with disk ([75e1959](https://github.com/yldfi/yldfi-rs/commit/75e1959621f45686831d479be9a35bc096c2c182))
* **ethcli:** kyberswap build checks its args; velora --side; owner ellipsis ([3e54827](https://github.com/yldfi/yldfi-rs/commit/3e54827e307999c4e07ff01bfaba48aa99c18aa5))
* **ethcli:** let log fetching react to typed RPC errors ([ffe79f7](https://github.com/yldfi/yldfi-rs/commit/ffe79f75dd7cca9e20a64261a3d7c1ec8db540a7))
* **ethcli:** mask SOCKS proxy credentials in config show ([1adc472](https://github.com/yldfi/yldfi-rs/commit/1adc4722e4a1f75191b1453d5c9c0e3d7ebe6afa))
* **ethcli:** match Yearn multicall results to the vaults queried ([2573e40](https://github.com/yldfi/yldfi-rs/commit/2573e40aa5058565cc0fdf2be6728a7a3fed2539))
* **ethcli:** name Cancun opcodes and keep disassembler output off stdout ([8c1dccf](https://github.com/yldfi/yldfi-rs/commit/8c1dccfac3c59ad48430e5e1ab52ef29ecd8983f))
* **ethcli:** never overwrite an unparsable address book or blacklist ([ec79be1](https://github.com/yldfi/yldfi-rs/commit/ec79be133a3e3ac997a1cbdf86a8e7a3fcc2172b))
* **ethcli:** normalise blacklist keys ([c6903bf](https://github.com/yldfi/yldfi-rs/commit/c6903bf8b4fe8a27b86697edc3693799aba88522))
* **ethcli:** one value/block parser for simulate; keep RPC URLs off argv ([8492f22](https://github.com/yldfi/yldfi-rs/commit/8492f22a58b8fb53d98e9fc9dcca2ff480a6f9f3))
* **ethcli:** only show normalised, displayable ENS reverse names ([10cdf92](https://github.com/yldfi/yldfi-rs/commit/10cdf9269587511fb2375c4772e7311aac0ac698))
* **ethcli:** page through Alchemy/Moralis NFTs and fetch chains concurrently ([377ee46](https://github.com/yldfi/yldfi-rs/commit/377ee460501b4a4d2662e6d0d5a5a6c56e1b9276))
* **ethcli:** parallel Chainlink registry reads; keep Data Streams error bodies ([6c23a41](https://github.com/yldfi/yldfi-rs/commit/6c23a412e4acffc68de02d8361c8948813c5dc3a))
* **ethcli:** parse eth/gwei amounts exactly and reject negative to-wei ([711a88d](https://github.com/yldfi/yldfi-rs/commit/711a88d5a24be54515af9f2f14e2d4e71a609270))
* **ethcli:** proxy handling in contract call and analyze --follow-proxy ([57e206d](https://github.com/yldfi/yldfi-rs/commit/57e206d85762f4e11cd2bce19de7bc7ce00af238))
* **ethcli:** quote exits non-zero on failure and parses amounts strictly ([469a3a8](https://github.com/yldfi/yldfi-rs/commit/469a3a833bb9ab7cceea18dc0b348f09ad42f803))
* **ethcli:** redact The Graph API key from all uniswap subgraph errors ([12893e0](https://github.com/yldfi/yldfi-rs/commit/12893e00986248255b408a2b9aa89a93dffa3c82))
* **ethcli:** redact The Graph API key from uniswap subgraph errors ([6f3e8bb](https://github.com/yldfi/yldfi-rs/commit/6f3e8bb1047ec80626f9831d930b5d9df86bce7f))
* **ethcli:** redact the token after an Authorization scheme ([68a2755](https://github.com/yldfi/yldfi-rs/commit/68a2755187bdbcda3dd15c89aa879ea854524d5e))
* **ethcli:** redact the whole Authorization/x-api-key header value ([f33bc1f](https://github.com/yldfi/yldfi-rs/commit/f33bc1f22c3967b1e85db88057890fb477557633))
* **ethcli:** redact URLs and bare secrets in sanitized error messages ([6f760a8](https://github.com/yldfi/yldfi-rs/commit/6f760a85ab693bd9b480c92f9d5670c41bc78828))
* **ethcli:** report price spread over all sources; fix Pyth confidence ([390fe63](https://github.com/yldfi/yldfi-rs/commit/390fe63f485894fa5c2d14d1ff55856c56056634))
* **ethcli:** report RPC errors instead of 'not found' during outages ([210ab77](https://github.com/yldfi/yldfi-rs/commit/210ab779f5c02fed5b20ec4a0f32cab6f3062fd3))
* **ethcli:** report Yearn portfolio failures per chain ([35a58a8](https://github.com/yldfi/yldfi-rs/commit/35a58a809e5cf9c830e923a33eeeef1868be87ff))
* **ethcli:** resolve price symbols on the requested chain ([e4d319b](https://github.com/yldfi/yldfi-rs/commit/e4d319b2c9104f2ee9580a0172ced23a9df4b373))
* **ethcli:** restrict CCIP-read gateway requests ([14cda09](https://github.com/yldfi/yldfi-rs/commit/14cda09115ad32825cd0dd923f80097361611207))
* **ethcli:** rpc prefers archive endpoints for old blocks; not found fails ([9ad9fed](https://github.com/yldfi/yldfi-rs/commit/9ad9fed5f6cf657f9adb56817874ecee45608359))
* **ethcli:** sanitise on-chain token symbols in the Alchemy portfolio ([0e70b56](https://github.com/yldfi/yldfi-rs/commit/0e70b5666031791e5c93e5eef47188c70a277505))
* **ethcli:** scale contract call --human output only for amount getters ([537368d](https://github.com/yldfi/yldfi-rs/commit/537368d714aa2e906c63fee82fd4a6fc5395c074))
* **ethcli:** scan the whole bytecode in security analysis ([9f653d6](https://github.com/yldfi/yldfi-rs/commit/9f653d6e7f1bdc2c353a2f2d2d9faa452a7f74c4))
* **ethcli:** send simulate overrides the way each backend expects ([2e6dca1](https://github.com/yldfi/yldfi-rs/commit/2e6dca15ddf1ab28595639bba81ff42cd7d54c35))
* **ethcli:** send the Etherscan key only to Etherscan API hosts ([cde9ffa](https://github.com/yldfi/yldfi-rs/commit/cde9ffacfcf81b72a2ec437ae779ef0b60b80e70))
* **ethcli:** signature cache reads hits, negative-caches only real misses ([1326738](https://github.com/yldfi/yldfi-rs/commit/132673801dfb595c99cada9a869cb81da63fb9c3))
* **ethcli:** simulate honours --chain and forwards gas settings ([57c38f6](https://github.com/yldfi/yldfi-rs/commit/57c38f67fc4a45bde64082f3df197e86de7e391b))
* **ethcli:** smart endpoint selection and stale Chainlink answers ([c507dc8](https://github.com/yldfi/yldfi-rs/commit/c507dc80f6d4e47dd18c9068aa512b4af90040f3))
* **ethcli:** stop capping account history at block 99,999,999 ([a6f5c17](https://github.com/yldfi/yldfi-rs/commit/a6f5c1762709218d046d7a2b4f57af4f533fafef))
* **ethcli:** token metadata cache expires, skips misses, keys by chain id ([658d0ff](https://github.com/yldfi/yldfi-rs/commit/658d0ffc42410c278b4062837a135dbacd3db887))
* **ethcli:** truncate yields/blacklist text by characters, not bytes ([7043400](https://github.com/yldfi/yldfi-rs/commit/704340071555f0b37e0df1f43f83b1677aade19b))
* **ethcli:** tx fails when nothing was analyzed; reject --batch-size 0 ([1908fd4](https://github.com/yldfi/yldfi-rs/commit/1908fd4a4d914d3a5fa07b6da3899a806791b1e4))
* **ethcli:** uniswap subgraph commands honour the chain and report failures ([e828f39](https://github.com/yldfi/yldfi-rs/commit/e828f39927fd83f3bc4cc36b2f5e41362b4443cf))
* **ethcli:** validate address imports; point key hints at real config ([53e4e5a](https://github.com/yldfi/yldfi-rs/commit/53e4e5af9eca9b78596cb7df5768e28e812c5bb4))
* **ethcli:** verify ENS reverse records and normalise names ([2a14159](https://github.com/yldfi/yldfi-rs/commit/2a1415977f94ffdd606c42a678f5e3d2b89dfd17))
* **ethcli:** whitelist blacklist-scan protocols by address, not name ([d7da2e8](https://github.com/yldfi/yldfi-rs/commit/d7da2e847b9abb5af7ba6fe8f91a4df7900f1a7e))
* **ethcli:** wrap native xDAI as WXDAI for CoW quotes on Gnosis ([41242d4](https://github.com/yldfi/yldfi-rs/commit/41242d499ad00ffa7d120999a91a5175b96f4ac8))
* **ethcli:** yields project prefilter, Yearn chains and partial Uniswap ([cc18cfd](https://github.com/yldfi/yldfi-rs/commit/cc18cfdfe2294d19703ffb6373085589dee8108b))
* handle dated upstream API changes (Etherscan, DefiLlama, Chainlink, Kong, CoW) ([b713e16](https://github.com/yldfi/yldfi-rs/commit/b713e1618c9a9ca3cd0d5d79cec0149c08498006))
* **kybr:** drop route fields v1 doesn't return ([b2d40b8](https://github.com/yldfi/yldfi-rs/commit/b2d40b8a33cba4734b2fc561055f52def63be272))
* **lfi:** fee is a fraction; status, connections and error fixes ([d967bb0](https://github.com/yldfi/yldfi-rs/commit/d967bb06363dd874b7b2501090fb8e1bbf891c59))
* **lfi:** use /v1/gas/prices/{chainId} ([23a2dec](https://github.com/yldfi/yldfi-rs/commit/23a2decc686a6304ddb9d3b5359dfed1ab2b2f8d))
* **mrls:** unwrap Moralis response envelopes and send required params ([59749f5](https://github.com/yldfi/yldfi-rs/commit/59749f5800378ab25f49a240e5b400b887c156fd))
* **mrls:** use Moralis error mapping and fix remaining response shapes ([60cfa9a](https://github.com/yldfi/yldfi-rs/commit/60cfa9af66f663f4230452e7f019bb17566dd3f0))
* smaller upstream API changes (0x, 1inch, Moralis, CoinGecko, Alchemy, LI.FI, KyberSwap) ([964be4c](https://github.com/yldfi/yldfi-rs/commit/964be4c1ba63778f9aac630b509886e0349123e7))
* **tndrly:** remodel actions, alerts, contracts and channels from the spec ([4929be9](https://github.com/yldfi/yldfi-rs/commit/4929be9cb52495937c3f5d05e2cc8ac88698ecba))
* **tndrly:** vnet callArgs, alert update merge, nested transaction_info ([c07bb48](https://github.com/yldfi/yldfi-rs/commit/c07bb484bde6314b47a0a23ca5180e870f90b414))
* **ykong:** require a chain for vault strategies, keep 5xx retryable ([8e23c79](https://github.com/yldfi/yldfi-rs/commit/8e23c799e87d607eaada928895a4b63141870bdb))
* **yldfi-common:** case-insensitive redaction, keep tx hashes, POL ([eace5ed](https://github.com/yldfi/yldfi-rs/commit/eace5ed073a90425b2be0f7ab3d9d5f63cccffdf))


### Performance Improvements

* **ethcli:** answer single signature lookups from the cache ([888feca](https://github.com/yldfi/yldfi-rs/commit/888feca2a1b0d6d10c652dfc5e7915b91dabab39))
* **ethcli:** look up 4byte signatures concurrently for --lookup ([a98161c](https://github.com/yldfi/yldfi-rs/commit/a98161c5afac5a7a66f5380523c5b758913c6e48))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * alcmy bumped from 0.2 to 0.3.0
    * cgko bumped from 0.1 to 0.2.0
    * dllma bumped from 0.1 to 0.2.0
    * mrls bumped from 0.2 to 0.3.0
    * dnapi bumped from 0.2 to 0.3.0
    * crv bumped from 0.1 to 0.2.0
    * pythc bumped from 0.2 to 0.2.1
    * tndrly bumped from 0.4 to 0.5.0
    * yldfi-common bumped from 0.1 to 0.1.6
    * openoc bumped from 0.1 to 0.2.0
    * cowp bumped from 0.1 to 0.2.0
    * kybr bumped from 0.1 to 0.2.0
    * zrxswap bumped from 0.1 to 0.2.0
    * oinch bumped from 0.1 to 0.2.0
    * lfi bumped from 0.1 to 0.2.0
    * vlra bumped from 0.1 to 0.2.0
    * ensof bumped from 0.1 to 0.2.0
    * unswp bumped from 0.1 to 0.1.7
    * ykong bumped from 0.1 to 0.1.6
    * gplus bumped from 0.1 to 0.2.0

## [0.23.6](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.23.5...ethcli-v0.23.6) (2026-10-20)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * sldt bumped from 0.2 to 0.2.1

## [0.23.5](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.23.4...ethcli-v0.23.5) (2026-10-13)


### Bug Fixes

* **ethcli:** upgrade ethcli-mcp in any same-user layout, with rollback ([#116](https://github.com/yldfi/yldfi-rs/issues/116)) ([b80af18](https://github.com/yldfi/yldfi-rs/commit/b80af18de193336d2c878fb28e82e9a91da15f25))

## [0.23.4](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.23.3...ethcli-v0.23.4) (2026-10-13)


### Bug Fixes

* **ethcli:** keep symlinked layouts intact on upgrade ([#91](https://github.com/yldfi/yldfi-rs/issues/91)) ([824c0cd](https://github.com/yldfi/yldfi-rs/commit/824c0cd6daacb3e54ecea9113c79fa6118b9d62c))

## [0.23.3](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.23.2...ethcli-v0.23.3) (2026-10-13)


### Bug Fixes

* **ethcli:** encode simulate --sig calldata natively ([#88](https://github.com/yldfi/yldfi-rs/issues/88)) ([5a9d116](https://github.com/yldfi/yldfi-rs/commit/5a9d116ebf091f157726f298f4cf0488bfbf87b9))

## [0.23.2](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.23.1...ethcli-v0.23.2) (2026-10-03)


### Features

* **ethcli:** add account history block bounds to CLI and MCP ([#86](https://github.com/yldfi/yldfi-rs/issues/86)) ([c0bf7e8](https://github.com/yldfi/yldfi-rs/commit/c0bf7e834647b7121cd5be033ee429a0129ec31b))

## [0.23.1](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.23.0...ethcli-v0.23.1) (2026-09-26)


### Bug Fixes

* **ethcli:** install upgraded binaries via temp file + rename ([#83](https://github.com/yldfi/yldfi-rs/issues/83)) ([804089e](https://github.com/yldfi/yldfi-rs/commit/804089e96bc33b4549f3067cadf67c9c1fc97faf))

## [0.23.0](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.22.4...ethcli-v0.23.0) (2026-09-25)


### ⚠ BREAKING CHANGES

* **sldt:** Error::Unauthorized and Error::RateLimited now carry data; ApiResponse.rate_limit is Option<RateLimit>; SearchResults gains fields.
* the `volume` and `market` modules, `Client::volume()`, `Client::market()`, the DiscoveryApi list/filter/token methods and their types, and TokenApi::{get_stats, get_exchange_*_tokens, get_by_symbols, get_holders_historical, get_pairs_stats, get_pair_snipers, get_bonding_status} (plus their response types) are removed. DiscoveryApi keeps get_token_analytics and get_token_score, which are still in the spec (scores are EVM-only).
* **pythc:** the default endpoint changed and price requests now fail with DomainError::Unauthorized unless an API key is configured.
* the removed alcmy methods/types, ethcli subcommands and MCP tools no longer exist. Use contracts-for-owner, contract-metadata (openSeaMetadata), is-spam and nfts-for-contract instead.

### Features

* remove sunset Alchemy NFT/Simulation APIs and Dune Sim integration ([#71](https://github.com/yldfi/yldfi-rs/issues/71)) ([416d973](https://github.com/yldfi/yldfi-rs/commit/416d97332c5e39696b10d522465a2b3e65b152b4))


### Bug Fixes

* DEX aggregator, Curve, Uniswap, yields and Kong bugs found by live smoke test ([#81](https://github.com/yldfi/yldfi-rs/issues/81)) ([730e9eb](https://github.com/yldfi/yldfi-rs/commit/730e9eb388557e434fd530c64d8fc1df17e7b9e8))
* **ethcli,unswp:** replace dead RPCs, fix V4 subgraph IDs, mainnet Data Streams, Etherscan sunset chains ([#72](https://github.com/yldfi/yldfi-rs/issues/72)) ([64ff968](https://github.com/yldfi/yldfi-rs/commit/64ff968a4d7166ab9a9c4e3f896bf8d816f53721))
* **ethcli:** stop leaking secrets, add RPC failover, fix bugs found by live smoke test ([#77](https://github.com/yldfi/yldfi-rs/issues/77)) ([ce2267b](https://github.com/yldfi/yldfi-rs/commit/ce2267b2d36712b9d883801eb8aead6fb271df06))
* market-data aggregators, DefiLlama/CoinGecko parsing, ccxt workarounds, MCP errors ([#78](https://github.com/yldfi/yldfi-rs/issues/78)) ([25af322](https://github.com/yldfi/yldfi-rs/commit/25af322ecce9f7bc291a2b685c1666ed855ee383))
* migrate DEX/aggregator clients off deprecated endpoints (cowp, oinch, vlra, openoc, crv, cgko, dllma) ([#74](https://github.com/yldfi/yldfi-rs/issues/74)) ([1981119](https://github.com/yldfi/yldfi-rs/commit/19811196ca836fa14a4364c8c758895da8411347))
* provider client bugs found by live smoke test (alcmy, tndrly, mrls, gplus) ([#75](https://github.com/yldfi/yldfi-rs/issues/75)) ([8b50186](https://github.com/yldfi/yldfi-rs/commit/8b50186a012a7dbdec8409f0e93287ef1c88c1f7))
* **pythc:** require API key for Pyth Hermes (Pyth Core upgrade) ([#70](https://github.com/yldfi/yldfi-rs/issues/70)) ([91d1d88](https://github.com/yldfi/yldfi-rs/commit/91d1d8861434b157804dc0b52199e2f33bc0ada4))
* remove dead Moralis/Tenderly endpoints, fix Dune API paths ([#73](https://github.com/yldfi/yldfi-rs/issues/73)) ([78db18e](https://github.com/yldfi/yldfi-rs/commit/78db18e22b7eadb8ad71ce3cefdbc21bf4ea117c))
* **sldt:** align Solodit client with the Findings API spec ([#76](https://github.com/yldfi/yldfi-rs/issues/76)) ([a04476e](https://github.com/yldfi/yldfi-rs/commit/a04476e9f20f42b034d0f6fa981dd34181e1765d))

## [0.22.4](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.22.3...ethcli-v0.22.4) (2026-07-13)


### Features

* **ethcli:** decode debug_traceTransaction traces into labeled call trees ([#65](https://github.com/yldfi/yldfi-rs/issues/65)) ([a3b7319](https://github.com/yldfi/yldfi-rs/commit/a3b731981d2f4d9c267c9af43f1a8e1f7c268475))


### Bug Fixes

* **dsim:** guard Dune Sim sunset, disable removed DeFi Positions ([#66](https://github.com/yldfi/yldfi-rs/issues/66)) ([00cddb0](https://github.com/yldfi/yldfi-rs/commit/00cddb0ae59dbfb87c48d44da5d87aa44b57d61c))
* **ethcli:** satisfy clippy 1.97 useless_borrows_in_formatting ([2a489e3](https://github.com/yldfi/yldfi-rs/commit/2a489e341bdd94c4da63e5cc2381a1c53610ef83))

## [0.22.2](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.22.1...ethcli-v0.22.2) (2026-05-10)


### Features

* add 'upgrade' command, keep 'update' for checking only ([e40ee32](https://github.com/yldfi/yldfi-rs/commit/e40ee325fefab3cb3795c05276bf362ede2a5ce7))
* add 130+ CLI commands for Alchemy & Moralis, fix formatting ([b580a6e](https://github.com/yldfi/yldfi-rs/commit/b580a6edb67179787771d854bc44dcec5ddfc8c0))
* add 169 MCP tools, fix deserialization bugs across Moralis/CoinGecko/Curve ([92085a1](https://github.com/yldfi/yldfi-rs/commit/92085a1fa7639eb1e2d62f8a0f2a836af264a257))
* add medium-effort API coverage — Tenderly batch, Dune CRUD, CowSwap orders ([5cdcf89](https://github.com/yldfi/yldfi-rs/commit/5cdcf892aab53199aa061021bac41d963be593ce))
* add multi-chain support and chainlist.org integration ([48c3e09](https://github.com/yldfi/yldfi-rs/commit/48c3e0943105f6680e65ec5743362649165b0f52))
* **ethcli:** add bytecode analysis and fix MCP bugs ([b74a17c](https://github.com/yldfi/yldfi-rs/commit/b74a17c2c0865fd335506f19fe4711a7c828ac4e))
* **ethcli:** add bytecode guard analysis and stabilize rpc selection ([7b4e3d1](https://github.com/yldfi/yldfi-rs/commit/7b4e3d1f5d96b11b3659d88d7d0f6399c099ec6e))
* **ethcli:** add direct DEX aggregator CLI commands ([f7ead70](https://github.com/yldfi/yldfi-rs/commit/f7ead7094e9f9e2ebad9ef93010f5e5a14b2aa73))
* **ethcli:** add Enso Finance as price source ([054e689](https://github.com/yldfi/yldfi-rs/commit/054e689b7caf177f747f6ba7f9bde4c3582affee))
* **ethcli:** add Enso Finance as price source in aggregator ([ff965d1](https://github.com/yldfi/yldfi-rs/commit/ff965d1d27423711e556e3d137936c7432239d4b))
* **ethcli:** add Kong vault-derived pricing source ([18ba09d](https://github.com/yldfi/yldfi-rs/commit/18ba09d8d9b504fbf234be75f9809816a24b9e4a))
* **ethcli:** add Kong vault-derived pricing source ([91a1eb4](https://github.com/yldfi/yldfi-rs/commit/91a1eb4fd5e6185c350d86c63807ff8ca7a85f3d))
* **simulate:** support Foundry 1.7 options ([541d308](https://github.com/yldfi/yldfi-rs/commit/541d3081c1d3011c63112cf5c8666b2c88c8e614))
* **tenderly:** full VNet integration with Admin RPC and simulation ([dac43e2](https://github.com/yldfi/yldfi-rs/commit/dac43e202028861fcb80474bf3b807560b6722bd))
* **tenderly:** full VNet integration with Admin RPC and simulation ([bb6d849](https://github.com/yldfi/yldfi-rs/commit/bb6d84985bf33a126c71fbcc0176c9605b219a85))


### Bug Fixes

* address Copilot review feedback for merged PRs ([4bec07c](https://github.com/yldfi/yldfi-rs/commit/4bec07cc1974b1ecb841cad2455ebaf7dbb5cf30))
* address Copilot review feedback for merged PRs ([b497355](https://github.com/yldfi/yldfi-rs/commit/b4973555548a5d2dd7fbcd0cdfcdaa90cdd62a58))
* address Copilot review feedback on PR [#38](https://github.com/yldfi/yldfi-rs/issues/38) ([79c9900](https://github.com/yldfi/yldfi-rs/commit/79c99002ad070ec849364e4194d68d210f1f633f))
* **crv:** update LendingVault struct to match Curve API response ([#19](https://github.com/yldfi/yldfi-rs/issues/19)) ([38a0bac](https://github.com/yldfi/yldfi-rs/commit/38a0bac6bdcae0772db212d5eae550ec25a8ec94))
* **ethcli-mcp:** harden MCP execution policy ([8f166a6](https://github.com/yldfi/yldfi-rs/commit/8f166a686cd22d8ecc721f290802d55f2cb8a7a1))
* **ethcli-mcp:** prevent data truncation in MCP tool outputs ([12da461](https://github.com/yldfi/yldfi-rs/commit/12da4612be2f9826971498a3c7a0c7a1c475e5f4))
* **ethcli:** fix 6 critical CLI bugs — gas estimate, beacon auth, allowance args, CCXT monthly, chainlink quote, sim overrides ([31b1cff](https://github.com/yldfi/yldfi-rs/commit/31b1cff89a1c0d150031a9a943a420eadae96aee)), closes [#37](https://github.com/yldfi/yldfi-rs/issues/37)
* **ethcli:** improve block ID parsing, node-type validation, and archive warnings ([0eddac0](https://github.com/yldfi/yldfi-rs/commit/0eddac0bf6fceb86a7679b6db92696437aab41e7))
* **ethcli:** improve Kong price source reliability ([#31](https://github.com/yldfi/yldfi-rs/issues/31)) ([4d8956a](https://github.com/yldfi/yldfi-rs/commit/4d8956a591e7d0e9a8bbe64dc4b7129c02195fdb))
* **ethcli:** improve price aggregation reliability and error reporting ([f6da4ae](https://github.com/yldfi/yldfi-rs/commit/f6da4aee814a8fb62c07ab9664b5b141c137b0a2))
* **ethcli:** increase download timeout for self-upgrade ([81a43a2](https://github.com/yldfi/yldfi-rs/commit/81a43a2b0330e1a0946b3523e9d1fb8f4a624658))
* **ethcli:** reduce false positives in bytecode security analysis ([2ca9421](https://github.com/yldfi/yldfi-rs/commit/2ca9421918fe27dbe32818834c3226138e539e31))
* **ethcli:** resolve clippy unnecessary_unwrap warning ([0b2934d](https://github.com/yldfi/yldfi-rs/commit/0b2934de93e308c9f3500ebd69381e852a74b862))
* **ethcli:** satisfy workspace clippy ([0296cbb](https://github.com/yldfi/yldfi-rs/commit/0296cbbbf988a5a4ed9d121a00d9c4b85be7bb22))
* replace stale chainlink streams sdk ([e2ec108](https://github.com/yldfi/yldfi-rs/commit/e2ec10801e7ff3ac9a115a73453177412230a853))
* resolve ~45 MCP parameter mismatches + 6 critical CLI bugs ([5d86ba6](https://github.com/yldfi/yldfi-rs/commit/5d86ba6384323977b49ea4c05342f92c5d1489a6))
* resolve ~45 MCP parameter mismatches + 6 critical CLI bugs ([#38](https://github.com/yldfi/yldfi-rs/issues/38)) ([5d86ba6](https://github.com/yldfi/yldfi-rs/commit/5d86ba6384323977b49ea4c05342f92c5d1489a6))
* resolve clippy print_literal warnings in chainlist output ([937fee1](https://github.com/yldfi/yldfi-rs/commit/937fee13f0466cd831edfb56360629b9ddf4fe2f))
* resolve clippy warnings ([3dcea82](https://github.com/yldfi/yldfi-rs/commit/3dcea82e8af3dcfe0f077365b90098e88f16a75b))
* resolve clippy warnings and doc test failure ([09ce397](https://github.com/yldfi/yldfi-rs/commit/09ce39721be834c176ce28229765752d722249a9))
* resolve clippy warnings in tests ([3da0cb0](https://github.com/yldfi/yldfi-rs/commit/3da0cb07d2dd1ba2d5febde875252dcab7efcf46))
* resolve clippy warnings in tx analyzer ([cd283d2](https://github.com/yldfi/yldfi-rs/commit/cd283d2446b7e9c670357e1af14e5ec6ea20dfaf))
* satisfy remaining rust 1.95 clippy lint ([0a6c25f](https://github.com/yldfi/yldfi-rs/commit/0a6c25f18e9a9e872b59d4dda3bf41b00d3c004b))
* satisfy rust 1.95 clippy lints ([4729526](https://github.com/yldfi/yldfi-rs/commit/4729526d86dd54b4d286261da3d4e86241aa5acf))
* satisfy rust 1.95 priority sort lint ([c2e98d9](https://github.com/yldfi/yldfi-rs/commit/c2e98d9004eeb8212d190043af697da190db85b4))
* support explicit contract signatures and dynamic abi decode ([f453b86](https://github.com/yldfi/yldfi-rs/commit/f453b86ce319f74d8a582501574f2c2352c474c2))
* **tests:** update chainlink_live tests for new fetch_price denomination param ([80a9960](https://github.com/yldfi/yldfi-rs/commit/80a9960e4bc8145925558f8c3e767d7dac393f4d))
* update Enso API client for new endpoints ([1c631e9](https://github.com/yldfi/yldfi-rs/commit/1c631e9eacc6d43813cd5d8160f37a0eb27706f1))
* use struct initializer syntax for Dune options (clippy::field_reassign_with_default) ([590551d](https://github.com/yldfi/yldfi-rs/commit/590551d37a6f3ced92086a78af9190952f509cc6))

## [0.22.1](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.22.0...ethcli-v0.22.1) (2026-05-10)

### Features

* **simulate:** pass Foundry 1.7 trace, replay, RPC, and Anvil fork options through to cast/anvil

### Dependencies

* **ethcli:** upgrade direct Alloy dependency to 2.x and foundry-block-explorers to 0.23

## [0.22.0](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.21.25...ethcli-v0.22.0) (2026-05-04)

### Features

* **contract:** add optional dispatcher mapping and side-effecting handler guard/check heuristics for unverified contract review
* **contract:** add proxy following to selector extraction
* **rpc:** prefer tested full/archive RPC endpoints over unknown endpoints for single-endpoint selection

### Bug Fixes

* **rpc:** keep restricted relay RPCs such as Flashbots as fallback-only for general read calls

## [0.21.25](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.21.24...ethcli-v0.21.25) (2026-04-22)


### Bug Fixes

* replace stale chainlink streams sdk ([e2ec108](https://github.com/yldfi/yldfi-rs/commit/e2ec10801e7ff3ac9a115a73453177412230a853))
* satisfy remaining rust 1.95 clippy lint ([0a6c25f](https://github.com/yldfi/yldfi-rs/commit/0a6c25f18e9a9e872b59d4dda3bf41b00d3c004b))
* satisfy rust 1.95 clippy lints ([4729526](https://github.com/yldfi/yldfi-rs/commit/4729526d86dd54b4d286261da3d4e86241aa5acf))
* satisfy rust 1.95 priority sort lint ([c2e98d9](https://github.com/yldfi/yldfi-rs/commit/c2e98d9004eeb8212d190043af697da190db85b4))
* support explicit contract signatures and dynamic abi decode ([f453b86](https://github.com/yldfi/yldfi-rs/commit/f453b86ce319f74d8a582501574f2c2352c474c2))

## [0.21.24](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.21.23...ethcli-v0.21.24) (2026-02-16)


### Bug Fixes

* **ethcli:** increase download timeout for self-upgrade ([81a43a2](https://github.com/yldfi/yldfi-rs/commit/81a43a2b0330e1a0946b3523e9d1fb8f4a624658))

## [0.21.23](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.21.22...ethcli-v0.21.23) (2026-02-16)


### Bug Fixes

* address Copilot review feedback on PR [#38](https://github.com/yldfi/yldfi-rs/issues/38) ([79c9900](https://github.com/yldfi/yldfi-rs/commit/79c99002ad070ec849364e4194d68d210f1f633f))
* **ethcli:** fix 6 critical CLI bugs — gas estimate, beacon auth, allowance args, CCXT monthly, chainlink quote, sim overrides ([31b1cff](https://github.com/yldfi/yldfi-rs/commit/31b1cff89a1c0d150031a9a943a420eadae96aee)), closes [#37](https://github.com/yldfi/yldfi-rs/issues/37)
* resolve ~45 MCP parameter mismatches + 6 critical CLI bugs ([5d86ba6](https://github.com/yldfi/yldfi-rs/commit/5d86ba6384323977b49ea4c05342f92c5d1489a6))
* resolve ~45 MCP parameter mismatches + 6 critical CLI bugs ([#38](https://github.com/yldfi/yldfi-rs/issues/38)) ([5d86ba6](https://github.com/yldfi/yldfi-rs/commit/5d86ba6384323977b49ea4c05342f92c5d1489a6))
* **tests:** update chainlink_live tests for new fetch_price denomination param ([80a9960](https://github.com/yldfi/yldfi-rs/commit/80a9960e4bc8145925558f8c3e767d7dac393f4d))

## [0.21.22](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.21.21...ethcli-v0.21.22) (2026-02-15)


### Bug Fixes

* **ethcli:** improve price aggregation reliability and error reporting ([f6da4ae](https://github.com/yldfi/yldfi-rs/commit/f6da4aee814a8fb62c07ab9664b5b141c137b0a2))

## [0.21.21](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.21.20...ethcli-v0.21.21) (2026-02-15)


### Bug Fixes

* **ethcli:** improve Kong price source reliability ([#31](https://github.com/yldfi/yldfi-rs/issues/31)) ([4d8956a](https://github.com/yldfi/yldfi-rs/commit/4d8956a591e7d0e9a8bbe64dc4b7129c02195fdb))

## [0.21.20](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.21.19...ethcli-v0.21.20) (2026-02-14)


### Features

* **ethcli:** add Enso Finance as price source ([054e689](https://github.com/yldfi/yldfi-rs/commit/054e689b7caf177f747f6ba7f9bde4c3582affee))
* **ethcli:** add Enso Finance as price source in aggregator ([ff965d1](https://github.com/yldfi/yldfi-rs/commit/ff965d1d27423711e556e3d137936c7432239d4b))
* **ethcli:** add Kong vault-derived pricing source ([18ba09d](https://github.com/yldfi/yldfi-rs/commit/18ba09d8d9b504fbf234be75f9809816a24b9e4a))
* **ethcli:** add Kong vault-derived pricing source ([91a1eb4](https://github.com/yldfi/yldfi-rs/commit/91a1eb4fd5e6185c350d86c63807ff8ca7a85f3d))


### Bug Fixes

* address Copilot review feedback for merged PRs ([4bec07c](https://github.com/yldfi/yldfi-rs/commit/4bec07cc1974b1ecb841cad2455ebaf7dbb5cf30))
* address Copilot review feedback for merged PRs ([b497355](https://github.com/yldfi/yldfi-rs/commit/b4973555548a5d2dd7fbcd0cdfcdaa90cdd62a58))

## [0.21.19](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.21.18...ethcli-v0.21.19) (2026-02-14)


### Features

* add multi-chain support and chainlist.org integration ([48c3e09](https://github.com/yldfi/yldfi-rs/commit/48c3e0943105f6680e65ec5743362649165b0f52))


### Bug Fixes

* resolve clippy print_literal warnings in chainlist output ([937fee1](https://github.com/yldfi/yldfi-rs/commit/937fee13f0466cd831edfb56360629b9ddf4fe2f))

## [0.21.18](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.21.17...ethcli-v0.21.18) (2026-02-13)


### Features

* add 130+ CLI commands for Alchemy & Moralis, fix formatting ([b580a6e](https://github.com/yldfi/yldfi-rs/commit/b580a6edb67179787771d854bc44dcec5ddfc8c0))
* add 169 MCP tools, fix deserialization bugs across Moralis/CoinGecko/Curve ([92085a1](https://github.com/yldfi/yldfi-rs/commit/92085a1fa7639eb1e2d62f8a0f2a836af264a257))
* add medium-effort API coverage — Tenderly batch, Dune CRUD, CowSwap orders ([5cdcf89](https://github.com/yldfi/yldfi-rs/commit/5cdcf892aab53199aa061021bac41d963be593ce))
* **tenderly:** full VNet integration with Admin RPC and simulation ([dac43e2](https://github.com/yldfi/yldfi-rs/commit/dac43e202028861fcb80474bf3b807560b6722bd))
* **tenderly:** full VNet integration with Admin RPC and simulation ([bb6d849](https://github.com/yldfi/yldfi-rs/commit/bb6d84985bf33a126c71fbcc0176c9605b219a85))


### Bug Fixes

* use struct initializer syntax for Dune options (clippy::field_reassign_with_default) ([590551d](https://github.com/yldfi/yldfi-rs/commit/590551d37a6f3ced92086a78af9190952f509cc6))

## [0.21.17](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.21.16...ethcli-v0.21.17) (2026-02-04)


### Bug Fixes

* **crv:** update LendingVault struct to match Curve API response ([#19](https://github.com/yldfi/yldfi-rs/issues/19)) ([38a0bac](https://github.com/yldfi/yldfi-rs/commit/38a0bac6bdcae0772db212d5eae550ec25a8ec94))

## [0.21.16](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.21.15...ethcli-v0.21.16) (2026-02-02)


### Features

* add 'upgrade' command, keep 'update' for checking only ([e40ee32](https://github.com/yldfi/yldfi-rs/commit/e40ee325fefab3cb3795c05276bf362ede2a5ce7))
* **ethcli:** add bytecode analysis and fix MCP bugs ([b74a17c](https://github.com/yldfi/yldfi-rs/commit/b74a17c2c0865fd335506f19fe4711a7c828ac4e))
* **ethcli:** add direct DEX aggregator CLI commands ([f7ead70](https://github.com/yldfi/yldfi-rs/commit/f7ead7094e9f9e2ebad9ef93010f5e5a14b2aa73))


### Bug Fixes

* **ethcli-mcp:** prevent data truncation in MCP tool outputs ([12da461](https://github.com/yldfi/yldfi-rs/commit/12da4612be2f9826971498a3c7a0c7a1c475e5f4))
* **ethcli:** improve block ID parsing, node-type validation, and archive warnings ([0eddac0](https://github.com/yldfi/yldfi-rs/commit/0eddac0bf6fceb86a7679b6db92696437aab41e7))
* **ethcli:** reduce false positives in bytecode security analysis ([2ca9421](https://github.com/yldfi/yldfi-rs/commit/2ca9421918fe27dbe32818834c3226138e539e31))
* **ethcli:** resolve clippy unnecessary_unwrap warning ([0b2934d](https://github.com/yldfi/yldfi-rs/commit/0b2934de93e308c9f3500ebd69381e852a74b862))
* resolve clippy warnings ([3dcea82](https://github.com/yldfi/yldfi-rs/commit/3dcea82e8af3dcfe0f077365b90098e88f16a75b))
* resolve clippy warnings and doc test failure ([09ce397](https://github.com/yldfi/yldfi-rs/commit/09ce39721be834c176ce28229765752d722249a9))
* resolve clippy warnings in tests ([3da0cb0](https://github.com/yldfi/yldfi-rs/commit/3da0cb07d2dd1ba2d5febde875252dcab7efcf46))
* resolve clippy warnings in tx analyzer ([cd283d2](https://github.com/yldfi/yldfi-rs/commit/cd283d2446b7e9c670357e1af14e5ec6ea20dfaf))
* update Enso API client for new endpoints ([1c631e9](https://github.com/yldfi/yldfi-rs/commit/1c631e9eacc6d43813cd5d8160f37a0eb27706f1))

## [0.21.15](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.21.14...ethcli-v0.21.15) (2026-02-02)


### Bug Fixes

* resolve clippy warnings in tests ([3da0cb0](https://github.com/yldfi/yldfi-rs/commit/3da0cb07d2dd1ba2d5febde875252dcab7efcf46))

## [0.21.14](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.21.13...ethcli-v0.21.14) (2026-01-30)


### Bug Fixes

* **ethcli:** reduce false positives in bytecode security analysis ([2ca9421](https://github.com/yldfi/yldfi-rs/commit/2ca9421918fe27dbe32818834c3226138e539e31))

## [0.21.13](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.21.12...ethcli-v0.21.13) (2026-01-30)


### Features

* add 'upgrade' command, keep 'update' for checking only ([e40ee32](https://github.com/yldfi/yldfi-rs/commit/e40ee325fefab3cb3795c05276bf362ede2a5ce7))
* **ethcli:** add bytecode analysis and fix MCP bugs ([b74a17c](https://github.com/yldfi/yldfi-rs/commit/b74a17c2c0865fd335506f19fe4711a7c828ac4e))


### Bug Fixes

* resolve clippy warnings ([3dcea82](https://github.com/yldfi/yldfi-rs/commit/3dcea82e8af3dcfe0f077365b90098e88f16a75b))

## [0.21.12](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.21.11...ethcli-v0.21.12) (2026-01-30)


### Bug Fixes

* update Enso API client for new endpoints ([1c631e9](https://github.com/yldfi/yldfi-rs/commit/1c631e9eacc6d43813cd5d8160f37a0eb27706f1))

## [0.21.11](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.21.10...ethcli-v0.21.11) (2026-01-29)


### Bug Fixes

* **ethcli-mcp:** prevent data truncation in MCP tool outputs ([12da461](https://github.com/yldfi/yldfi-rs/commit/12da4612be2f9826971498a3c7a0c7a1c475e5f4))
* resolve clippy warnings in tx analyzer ([cd283d2](https://github.com/yldfi/yldfi-rs/commit/cd283d2446b7e9c670357e1af14e5ec6ea20dfaf))

## [0.21.10](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.21.9...ethcli-v0.21.10) (2026-01-28)


### Features

* **ethcli:** add direct DEX aggregator CLI commands ([f7ead70](https://github.com/yldfi/yldfi-rs/commit/f7ead7094e9f9e2ebad9ef93010f5e5a14b2aa73))


### Bug Fixes

* resolve clippy warnings and doc test failure ([09ce397](https://github.com/yldfi/yldfi-rs/commit/09ce39721be834c176ce28229765752d722249a9))

## [0.21.9](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.21.8...ethcli-v0.21.9) (2026-01-27)


### Features

* **gplus:** add GoPlus Security API client crate ([e7d8505](https://github.com/yldfi/yldfi-rs/commit/e7d85053f49d3988affb68d8e6adbc94762e89f6))
* **sldt:** add Solodit vulnerability database client ([0593418](https://github.com/yldfi/yldfi-rs/commit/05934189ea2cce326caf7887d58669e883e641ca))

## [0.21.8](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.21.7...ethcli-v0.21.8) (2026-01-26)


### Features

* add ykong (Yearn Kong) and unswp improvements ([f065b43](https://github.com/yldfi/yldfi-rs/commit/f065b4313245716d0671df278441bc05f048f872))
* **ethcli:** add Uniswap V2/V3/V4 support and refactor API clients ([46df1e0](https://github.com/yldfi/yldfi-rs/commit/46df1e0b7bdf733f504b00931cd310ec429cc0c7))


### Bug Fixes

* address 14 issues from multi-agent code review ([d1e8de0](https://github.com/yldfi/yldfi-rs/commit/d1e8de0428b0380572cd01ffd1053649bc94840f))
* address 44 issues from multi-agent code review ([5812bae](https://github.com/yldfi/yldfi-rs/commit/5812baea74461394a0f8a68ec490987b1cda168d))
* address 8 issues from follow-up code review ([97a3f18](https://github.com/yldfi/yldfi-rs/commit/97a3f18b7e6b17e2984949d3daa968adf225e027))
* address 9 issues from fresh code review ([ee275fe](https://github.com/yldfi/yldfi-rs/commit/ee275fe54a46e5b93ec1aae91a8afef38fe2c967))
* **ethcli:** address 16 issues from multi-agent code review ([09f50be](https://github.com/yldfi/yldfi-rs/commit/09f50be38184ce4b0f35302da49965d66910c3b3))


### Performance Improvements

* **ethcli:** optimize HTTP client pooling and reduce allocations ([6f7886e](https://github.com/yldfi/yldfi-rs/commit/6f7886ea89f013398099e824fc5576985e675eaa))

## [0.21.7](https://github.com/yldfi/yldfi-rs/compare/ethcli-v0.21.6...ethcli-v0.21.7) (2026-01-23)


### Features

* **ethcli:** add SecretString for API key protection and chainlink/pyth modules ([58ee636](https://github.com/yldfi/yldfi-rs/commit/58ee63625b76a83d55a8f27611f2f62c2e00e241))
* implement review agent recommendations ([f8c9f42](https://github.com/yldfi/yldfi-rs/commit/f8c9f42813785c96a8bd5f694bbcf56fb6c16b49))


### Bug Fixes

* handle uint80 round IDs in Chainlink price feeds ([28c391e](https://github.com/yldfi/yldfi-rs/commit/28c391e7466c78a6f303b6d64fca8b55c84085aa))
* resolve clippy warnings in chainlink.rs ([3be41f5](https://github.com/yldfi/yldfi-rs/commit/3be41f54f3f4aed154c73e980c568e10a8051baf))

## [0.21.2](https://github.com/yldfi/ethcli/compare/v0.21.1...v0.21.2) (2026-01-13)


### Bug Fixes

* **tenderly:** update tndrly to 0.3.2 and fix contracts add ([e4ae597](https://github.com/yldfi/ethcli/commit/e4ae597a2c64e15bcf25eeb8a8326c46e6e0b48c))

## [0.21.1](https://github.com/yldfi/ethcli/compare/v0.21.0...v0.21.1) (2026-01-12)


### Bug Fixes

* **tenderly:** update for tndrly 0.3.1 API changes ([181984a](https://github.com/yldfi/ethcli/commit/181984adef32521ba6bc028b1a8dfbb3ad8dde62))

## [0.21.0](https://github.com/yldfi/ethcli/compare/v0.20.1...v0.21.0) (2026-01-12)


### Features

* **tenderly:** add admin RPC and delivery channels ([f5e16e3](https://github.com/yldfi/ethcli/commit/f5e16e31772698e86a4093e9955bebb529ec5ab5))

## [0.20.0](https://github.com/yldfi/ethcli/compare/v0.19.0...v0.20.0) (2026-01-12)


### Features

* add full Tenderly API support ([a2e5779](https://github.com/yldfi/ethcli/commit/a2e5779ee93b0a69d8323d0cc84f3c9bab8d2861))
* add state overrides for debug/trace backends and tndrly 0.2 params ([2e52910](https://github.com/yldfi/ethcli/commit/2e529109954c042659e1c53db467f92b52a31fc3))


### Bug Fixes

* add abi alias to contract abi command ([268c2e2](https://github.com/yldfi/ethcli/commit/268c2e2c8e8d471d0efe1af72c286d4ade50cfcb))

## [0.19.0](https://github.com/yldfi/ethcli/compare/v0.18.0...v0.19.0) (2026-01-10)


### Features

* add negative caching for signature lookups (24h TTL) ([9cfd108](https://github.com/yldfi/ethcli/commit/9cfd108))
* add OutputFormat enum with clap ValueEnum derive ([9cfd108](https://github.com/yldfi/ethcli/commit/9cfd108))
* add command aliases: bal, src, info, abi ([9cfd108](https://github.com/yldfi/ethcli/commit/9cfd108))


### Security

* set 0600 permissions on config, addressbook, and cache files ([9cfd108](https://github.com/yldfi/ethcli/commit/9cfd108))

## [0.18.0](https://github.com/yldfi/ethcli/compare/v0.17.0...v0.18.0) (2026-01-10)


### Features

* enhance token balance with multiple holders and ETH support ([23cff93](https://github.com/yldfi/ethcli/commit/23cff93276f4428fb563639641f62bbf13798ecd))
* support multiple tokens in token balance command ([499060b](https://github.com/yldfi/ethcli/commit/499060b76fa46eaa1d4b6d36aae46e41f8b87fd7))

## [0.17.0](https://github.com/yldfi/ethcli/compare/v0.16.0...v0.17.0) (2026-01-10)


### Features

* add --tag option to token balance command ([85ca095](https://github.com/yldfi/ethcli/commit/85ca095c3767cc2f02d7ed185127beac95b3fcd8))

## [0.16.0](https://github.com/yldfi/ethcli/compare/v0.15.0...v0.16.0) (2026-01-10)


### Features

* implement token balance command ([0f54a2a](https://github.com/yldfi/ethcli/commit/0f54a2afa94cf84f38fbc06649022155e8903e33))

## [0.15.0](https://github.com/yldfi/ethcli/compare/v0.14.1...v0.15.0) (2026-01-10)


### Features

* resolve address labels in simulate commands ([bd7da93](https://github.com/yldfi/ethcli/commit/bd7da932f3370da64b312ad26316f1de22e890bf))

## [0.14.1](https://github.com/yldfi/ethcli/compare/v0.14.0...v0.14.1) (2026-01-10)


### Bug Fixes

* filter debug/trace endpoints by chain ([6e7e99e](https://github.com/yldfi/ethcli/commit/6e7e99e9d6bfade96635afe68a54f77284e27c08))

## [0.14.0](https://github.com/yldfi/ethcli/compare/v0.13.0...v0.14.0) (2026-01-10)


### Features

* add --dry-run flag to simulate commands ([6535b32](https://github.com/yldfi/ethcli/commit/6535b326eb68438dbf4b6eaa6c57492149e0216f))
* expand dry-run formats and add --show-secrets flag ([0ff9cc8](https://github.com/yldfi/ethcli/commit/0ff9cc856653c2c79a52730462ed78c1e73612f3))

## [0.2.0](https://github.com/yldfi/ethcli/compare/v0.1.0...v0.2.0) (2026-01-10)


### Features

* add --since option and fix tuple[] ABI parsing ([2bf15e6](https://github.com/yldfi/ethcli/commit/2bf15e6c7f8e509b4e80effcea66e2c656667996))
* add address book, Multicall3 batching, and smart endpoint selection ([ec8c31c](https://github.com/yldfi/ethcli/commit/ec8c31cec1283b4e7e33c95fab9872f21086e594))
* add cast, rpc, and ens commands ([4da02b2](https://github.com/yldfi/ethcli/commit/4da02b243d6e831c2f70cbb9ebc3cf1d4a382b34))
* add comprehensive Etherscan API commands via foundry-block-explorers ([c07c803](https://github.com/yldfi/ethcli/commit/c07c80384d93d6f6eb26c9212f260641cf8e2d22))
* add multiple events, auto from_block, and topic hash support ([2685628](https://github.com/yldfi/ethcli/commit/2685628afe7c561e4af1690138e3d23d5ad08b82))
* add proxy detection, human-readable output, and explorer links ([ae4093d](https://github.com/yldfi/ethcli/commit/ae4093de70b0602aec60177aa783d62f277a27bd))
* add release-please for automated versioning ([c085cff](https://github.com/yldfi/ethcli/commit/c085cff513972e04c87be254543a2a99db2d862b))
* add tx command for transaction analysis with hybrid signature caching ([e4514a1](https://github.com/yldfi/ethcli/commit/e4514a1e25863d1ad08553db0755b8ecf93ce802))
* **contract:** add contract call with auto-ABI fetch ([a4d91e3](https://github.com/yldfi/ethcli/commit/a4d91e392f0fb84bffd6e898f5c2825feb5be408))
* improve CLI usability with ENS resolution, signature prioritization, and output ordering ([99dd5d0](https://github.com/yldfi/ethcli/commit/99dd5d0a12b4210c63ed4e1bae5ea0fa40b358c6))
* **logs:** add --timestamps flag to include block timestamps ([ae39749](https://github.com/yldfi/ethcli/commit/ae39749bab569f02f1145961d7c6d4338261a220))
* **rpc:** add signature support to rpc call command ([c576a68](https://github.com/yldfi/ethcli/commit/c576a6840b35c942f8422e1b08ae08c522232fc9))
* unified RPC endpoint management with auto-optimization ([28b1a56](https://github.com/yldfi/ethcli/commit/28b1a56de86af252d5754e66b121be617bdfe7a0))


### Bug Fixes

* add filename length limit and Windows reserved name check ([837cdbc](https://github.com/yldfi/ethcli/commit/837cdbce48aec57f50dc6e5d5ee56ba6cfc0b4af))
* address critical issues from second code review ([d41f0db](https://github.com/yldfi/ethcli/commit/d41f0db649dd1ae460c454fb9a14738050e97b83))
* address security and performance issues from code review ([74baef7](https://github.com/yldfi/ethcli/commit/74baef78e5cb0a55eccad1ed36b257aa49f804ba))
* address security and robustness issues from code review ([853ee84](https://github.com/yldfi/ethcli/commit/853ee848799c4705dd04df48cb526be6daa64907))
* case-insensitive event name matching ([5d860cb](https://github.com/yldfi/ethcli/commit/5d860cb196dc357199a5cb76d0c8861c0c6ba306))
* event filter in raw mode and add event name lookup ([1e7ee9e](https://github.com/yldfi/ethcli/commit/1e7ee9e2397e67ae141e17e44e8fcbe97913cf2a))
* read etherscan_api_key from config file for all commands ([acf568f](https://github.com/yldfi/ethcli/commit/acf568fce1f9abe67b8b955d9d920b3f7c481316))
* release workflow packages ethcli binary instead of eth-log-fetch ([d55f9d8](https://github.com/yldfi/ethcli/commit/d55f9d8f54481587e31685d10c68875abf7cd4e5))
* remove trailing_var_arg to fix CLI flag parsing in simulate ([35ca014](https://github.com/yldfi/ethcli/commit/35ca014606b24d5f92492774c6244232005c7743))
* resolve clippy and formatting issues ([4e5441d](https://github.com/yldfi/ethcli/commit/4e5441d5b28302517da52df1d59e516c18e45e8c))
* security hardening from multi-round AI code reviews ([11dac38](https://github.com/yldfi/ethcli/commit/11dac38c0f2e8d7582fe68ff23b7421295521017))
* try multiple RPC endpoints when tx/receipt not found ([f69e677](https://github.com/yldfi/ethcli/commit/f69e67717b14597126efd6b3c5031cae5c782c54))
* update release workflow to use ethcli binary name ([8d1d5e4](https://github.com/yldfi/ethcli/commit/8d1d5e45805cbe2352bf5e6a3161834779c79da7))
* update to connect_http for alloy 1.2 compatibility ([9b28877](https://github.com/yldfi/ethcli/commit/9b288779ed49108d6ab5c2725bc673126b8c40b2))
* use ASCII-only chars in filename sanitization ([aa13b3f](https://github.com/yldfi/ethcli/commit/aa13b3f244df23dc9a4e9f8228799aa8b128d83b))


### Performance Improvements

* parallelize transaction and receipt fetching ([ea2cbed](https://github.com/yldfi/ethcli/commit/ea2cbed01d9655242e3c36d567a85762dc87b237))

## [0.12.0](https://github.com/yldfi/ethcli/compare/v0.11.1...v0.12.0) (2025-12-30)


### Features

* add --since option and fix tuple[] ABI parsing ([c3ba737](https://github.com/yldfi/ethcli/commit/c3ba7374240b07ff1be6ec4b8e4adc33e23f0b10))

## [0.11.1](https://github.com/yldfi/ethcli/compare/v0.11.0...v0.11.1) (2025-12-30)


### Bug Fixes

* read etherscan_api_key from config file for all commands ([876ad37](https://github.com/yldfi/ethcli/commit/876ad371fda7337807f49c79743ce0d3cc64460b))
* resolve clippy and formatting issues ([baf938b](https://github.com/yldfi/ethcli/commit/baf938ba98a7505b8c358b51b2e5cca6462468be))

## [0.11.0](https://github.com/yldfi/ethcli/compare/v0.10.0...v0.11.0) (2025-12-26)


### Features

* add address book, Multicall3 batching, and smart endpoint selection ([fc7d8c0](https://github.com/yldfi/ethcli/commit/fc7d8c0f448b967979eb0d4866d8d98c50558f0f))


### Performance Improvements

* parallelize transaction and receipt fetching ([ccf9e19](https://github.com/yldfi/ethcli/commit/ccf9e19912bea2da0f0dd515ef4e497ba55574d8))

## [0.10.0](https://github.com/yldfi/ethcli/compare/v0.9.0...v0.10.0) (2025-12-25)


### Features

* improve CLI usability with ENS resolution, signature prioritization, and output ordering ([7040982](https://github.com/yldfi/ethcli/commit/704098231f0f56f75fb75db4e9352751cc60baee))

## [0.9.0](https://github.com/yldfi/ethcli/compare/v0.8.0...v0.9.0) (2025-12-24)


### Features

* add proxy detection, human-readable output, and explorer links ([7511fc9](https://github.com/yldfi/ethcli/commit/7511fc964301a015e844175703b515c39f63b540))

## [0.8.0](https://github.com/yldfi/ethcli/compare/v0.7.0...v0.8.0) (2025-12-24)


### Features

* **contract:** add contract call with auto-ABI fetch ([75ce4cb](https://github.com/yldfi/ethcli/commit/75ce4cb8db61643cb5805b09c083f31862df2dbd))
* **logs:** add --timestamps flag to include block timestamps ([a371faa](https://github.com/yldfi/ethcli/commit/a371faa7a5dc14b2481fd90c1e0a4791c17a98fe))


### Bug Fixes

* add filename length limit and Windows reserved name check ([e84c3d8](https://github.com/yldfi/ethcli/commit/e84c3d8cf892119508789bd416a4c3d8444a12ea))
* address critical issues from second code review ([0559ffd](https://github.com/yldfi/ethcli/commit/0559ffd0197eacb07f9b094f067edde072bf93f0))
* address security and performance issues from code review ([5feb14e](https://github.com/yldfi/ethcli/commit/5feb14ee6491d6a00b595e3ff71ed40d2e4bb93e))
* use ASCII-only chars in filename sanitization ([80405a8](https://github.com/yldfi/ethcli/commit/80405a81bbea09552c2e0b4b7e59340f41bdf748))

## [0.7.0](https://github.com/yldfi/ethcli/compare/v0.6.0...v0.7.0) (2025-12-24)


### Features

* **rpc:** add signature support to rpc call command ([bd43d24](https://github.com/yldfi/ethcli/commit/bd43d241d82e0430ce291df4e84818e1c1e66564))

## [0.6.0](https://github.com/yldfi/ethcli/compare/v0.5.1...v0.6.0) (2025-12-24)


### Features

* unified RPC endpoint management with auto-optimization ([4d71d0b](https://github.com/yldfi/ethcli/commit/4d71d0bc29fe8fdb646eaba531e1fea74bd6db93))

## [0.5.1](https://github.com/yldfi/ethcli/compare/v0.5.0...v0.5.1) (2025-12-23)


### Bug Fixes

* release workflow packages ethcli binary instead of eth-log-fetch ([e70c62a](https://github.com/yldfi/ethcli/commit/e70c62afd6524d04819862f37b2ed872665b5c02))

## [0.5.0](https://github.com/yldfi/ethcli/compare/v0.4.0...v0.5.0) (2025-12-23)


### Features

* add cast, rpc, and ens commands ([6d6a784](https://github.com/yldfi/ethcli/commit/6d6a784625a1ba688df0ad9879721917e2b608b3))


### Bug Fixes

* update release workflow to use ethcli binary name ([0e25f1b](https://github.com/yldfi/ethcli/commit/0e25f1ba4dd74b6165ed7e46bba4de075fe7ed75))

## [0.4.0](https://github.com/michaeldim/eth-log-fetcher/compare/v0.3.2...v0.4.0) (2025-12-23)


### Features

* add comprehensive Etherscan API commands via foundry-block-explorers ([df9ad06](https://github.com/michaeldim/eth-log-fetcher/commit/df9ad06b202acf001ae01f8f82ba9475660d7973))


### Bug Fixes

* update to connect_http for alloy 1.2 compatibility ([6bd1d7e](https://github.com/michaeldim/eth-log-fetcher/commit/6bd1d7eb5be3fdf9f43f63dce529c25cc7f15c2b))

## [0.2.0](https://github.com/michaeldim/eth-log-fetcher/compare/v0.1.0...v0.2.0) (2025-12-19)


### Features

* add release-please for automated versioning ([c085cff](https://github.com/michaeldim/eth-log-fetcher/commit/c085cff513972e04c87be254543a2a99db2d862b))


### Bug Fixes

* security hardening from multi-round AI code reviews ([11dac38](https://github.com/michaeldim/eth-log-fetcher/commit/11dac38c0f2e8d7582fe68ff23b7421295521017))
