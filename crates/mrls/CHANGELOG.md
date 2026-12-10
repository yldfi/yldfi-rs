# Changelog

## [0.3.6](https://github.com/yldfi/yldfi-rs/compare/mrls-v0.3.5...mrls-v0.3.6) (2026-12-10)


### Bug Fixes

* handle upstream API changes and a WAF false alarm in the weekly checks ([#348](https://github.com/yldfi/yldfi-rs/issues/348)) ([26bd046](https://github.com/yldfi/yldfi-rs/commit/26bd046e51281ed708a695c5f09bbf3ad38342f6))

## [0.3.5](https://github.com/yldfi/yldfi-rs/compare/mrls-v0.3.4...mrls-v0.3.5) (2026-11-23)


### Features

* Moralis active-chains filter and lighter dev builds ([#308](https://github.com/yldfi/yldfi-rs/issues/308)) ([96c31b2](https://github.com/yldfi/yldfi-rs/commit/96c31b21bbcdaf754a6410417b14596a7197d962))

## [0.3.4](https://github.com/yldfi/yldfi-rs/compare/mrls-v0.3.3...mrls-v0.3.4) (2026-11-16)


### Features

* **mrls:** add wallet insight and historical token score ([#242](https://github.com/yldfi/yldfi-rs/issues/242)) ([0b03f15](https://github.com/yldfi/yldfi-rs/commit/0b03f15d58bc40cbf0f50590e51876f23aa2c0a3))

## [0.3.3](https://github.com/yldfi/yldfi-rs/compare/mrls-v0.3.2...mrls-v0.3.3) (2026-11-16)


### Bug Fixes

* **mrls:** accept Moralis numbers sent as strings, and two response shapes ([#224](https://github.com/yldfi/yldfi-rs/issues/224)) ([cae16b8](https://github.com/yldfi/yldfi-rs/commit/cae16b8209a6bd67e92e9deddd379fd0a196cdfd))

## [0.3.2](https://github.com/yldfi/yldfi-rs/compare/mrls-v0.3.1...mrls-v0.3.2) (2026-11-09)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * yldfi-common bumped from 0.1.6 to 0.1.7

## [0.3.1](https://github.com/yldfi/yldfi-rs/compare/mrls-v0.3.0...mrls-v0.3.1) (2026-11-09)


### Features

* **ethcli:** moralis token price --block and llama coins historical --search-width ([#191](https://github.com/yldfi/yldfi-rs/issues/191)) ([93de870](https://github.com/yldfi/yldfi-rs/commit/93de8708cb0cb6f23996b3ae1560a2201537d6c3))

## [0.3.0](https://github.com/yldfi/yldfi-rs/compare/mrls-v0.2.0...mrls-v0.3.0) (2026-10-21)


### Bug Fixes

* **mrls:** unwrap Moralis response envelopes and send required params ([59749f5](https://github.com/yldfi/yldfi-rs/commit/59749f5800378ab25f49a240e5b400b887c156fd))
* **mrls:** use Moralis error mapping and fix remaining response shapes ([60cfa9a](https://github.com/yldfi/yldfi-rs/commit/60cfa9af66f663f4230452e7f019bb17566dd3f0))
* route API errors through yldfi-common and redact API keys ([f5595c5](https://github.com/yldfi/yldfi-rs/commit/f5595c5dc4a6a2d496e6a3565c4d6eb20d6a5232))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * yldfi-common bumped from 0.1 to 0.1.6

## [0.2.0](https://github.com/yldfi/yldfi-rs/compare/mrls-v0.1.10...mrls-v0.2.0) (2026-09-25)


### ⚠ BREAKING CHANGES

* the `volume` and `market` modules, `Client::volume()`, `Client::market()`, the DiscoveryApi list/filter/token methods and their types, and TokenApi::{get_stats, get_exchange_*_tokens, get_by_symbols, get_holders_historical, get_pairs_stats, get_pair_snipers, get_bonding_status} (plus their response types) are removed. DiscoveryApi keeps get_token_analytics and get_token_score, which are still in the spec (scores are EVM-only).

### Bug Fixes

* provider client bugs found by live smoke test (alcmy, tndrly, mrls, gplus) ([#75](https://github.com/yldfi/yldfi-rs/issues/75)) ([8b50186](https://github.com/yldfi/yldfi-rs/commit/8b50186a012a7dbdec8409f0e93287ef1c88c1f7))
* remove dead Moralis/Tenderly endpoints, fix Dune API paths ([#73](https://github.com/yldfi/yldfi-rs/issues/73)) ([78db18e](https://github.com/yldfi/yldfi-rs/commit/78db18e22b7eadb8ad71ce3cefdbc21bf4ea117c))

## [0.1.10](https://github.com/yldfi/yldfi-rs/compare/mrls-v0.1.9...mrls-v0.1.10) (2026-05-10)


### Features

* add 169 MCP tools, fix deserialization bugs across Moralis/CoinGecko/Curve ([92085a1](https://github.com/yldfi/yldfi-rs/commit/92085a1fa7639eb1e2d62f8a0f2a836af264a257))
* **ethcli:** add bytecode analysis and fix MCP bugs ([b74a17c](https://github.com/yldfi/yldfi-rs/commit/b74a17c2c0865fd335506f19fe4711a7c828ac4e))
* **tenderly:** full VNet integration with Admin RPC and simulation ([dac43e2](https://github.com/yldfi/yldfi-rs/commit/dac43e202028861fcb80474bf3b807560b6722bd))


### Bug Fixes

* moralis API deserialization and tenderly vnet simulate ([37f1431](https://github.com/yldfi/yldfi-rs/commit/37f14315902f9ddb7c59bfa79847656c6969074f))
* **mrls:** handle arbitrary precision json numbers ([bb04703](https://github.com/yldfi/yldfi-rs/commit/bb0470306a366e9eb0cabc25f89b607147e188f2))
* rename colliding example filenames across crates ([d12f5b2](https://github.com/yldfi/yldfi-rs/commit/d12f5b2d977df3dc0a56c016a793d8bf37ed0c64))
* resolve clippy warnings for too_many_arguments and useless_format ([68ac6d0](https://github.com/yldfi/yldfi-rs/commit/68ac6d035360d87061507928db95dcaf346648ac))
* update Enso API client for new endpoints ([1c631e9](https://github.com/yldfi/yldfi-rs/commit/1c631e9eacc6d43813cd5d8160f37a0eb27706f1))

## [0.1.9](https://github.com/yldfi/yldfi-rs/compare/mrls-v0.1.8...mrls-v0.1.9) (2026-05-10)

### Bug Fixes

* **mrls:** make numeric deserializers stable under workspace serde_json feature unification

## [0.1.8](https://github.com/yldfi/yldfi-rs/compare/mrls-v0.1.7...mrls-v0.1.8) (2026-02-15)


### Bug Fixes

* rename colliding example filenames across crates ([d12f5b2](https://github.com/yldfi/yldfi-rs/commit/d12f5b2d977df3dc0a56c016a793d8bf37ed0c64))

## [0.1.7](https://github.com/yldfi/yldfi-rs/compare/mrls-v0.1.6...mrls-v0.1.7) (2026-02-13)


### Bug Fixes

* moralis API deserialization and tenderly vnet simulate ([37f1431](https://github.com/yldfi/yldfi-rs/commit/37f14315902f9ddb7c59bfa79847656c6969074f))

## [0.1.6](https://github.com/yldfi/yldfi-rs/compare/mrls-v0.1.5...mrls-v0.1.6) (2026-02-13)


### Features

* add 169 MCP tools, fix deserialization bugs across Moralis/CoinGecko/Curve ([92085a1](https://github.com/yldfi/yldfi-rs/commit/92085a1fa7639eb1e2d62f8a0f2a836af264a257))
* **tenderly:** full VNet integration with Admin RPC and simulation ([dac43e2](https://github.com/yldfi/yldfi-rs/commit/dac43e202028861fcb80474bf3b807560b6722bd))


### Bug Fixes

* resolve clippy warnings for too_many_arguments and useless_format ([68ac6d0](https://github.com/yldfi/yldfi-rs/commit/68ac6d035360d87061507928db95dcaf346648ac))

## [0.1.5](https://github.com/yldfi/yldfi-rs/compare/mrls-v0.1.4...mrls-v0.1.5) (2026-01-30)


### Features

* **ethcli:** add bytecode analysis and fix MCP bugs ([b74a17c](https://github.com/yldfi/yldfi-rs/commit/b74a17c2c0865fd335506f19fe4711a7c828ac4e))

## [0.1.4](https://github.com/yldfi/yldfi-rs/compare/mrls-v0.1.3...mrls-v0.1.4) (2026-01-30)


### Bug Fixes

* update Enso API client for new endpoints ([1c631e9](https://github.com/yldfi/yldfi-rs/commit/1c631e9eacc6d43813cd5d8160f37a0eb27706f1))

## [0.1.3](https://github.com/yldfi/yldfi-rs/compare/mrls-v0.1.2...mrls-v0.1.3) (2026-01-27)


### Features

* **sldt:** add Solodit vulnerability database client ([0593418](https://github.com/yldfi/yldfi-rs/commit/05934189ea2cce326caf7887d58669e883e641ca))

## [0.1.2](https://github.com/yldfi/yldfi-rs/compare/mrls-v0.1.1...mrls-v0.1.2) (2026-01-26)


### Bug Fixes

* address 8 issues from follow-up code review ([97a3f18](https://github.com/yldfi/yldfi-rs/commit/97a3f18b7e6b17e2984949d3daa968adf225e027))
* address 9 issues from fresh code review ([ee275fe](https://github.com/yldfi/yldfi-rs/commit/ee275fe54a46e5b93ec1aae91a8afef38fe2c967))

## [0.1.1](https://github.com/yldfi/yldfi-rs/compare/mrls-v0.1.0...mrls-v0.1.1) (2026-01-17)


### Features

* comprehensive codebase improvements and new API crates ([d0c2831](https://github.com/yldfi/yldfi-rs/commit/d0c2831dfe6242bfd8cff8f983fe6bf7c62e8af9))
* **mrls:** implement complete Moralis Web3 API coverage ([63d8328](https://github.com/yldfi/yldfi-rs/commit/63d8328e5bb384aa5c7e9f6d0438b5df1bda61c7))
* rename curve-api to crv, add mrls (Moralis) crate ([804e86c](https://github.com/yldfi/yldfi-rs/commit/804e86cfd381e131a1d9706ddabaf5a473905e4c))


### Bug Fixes

* **mrls:** reduce keywords to 5 (crates.io limit) ([bb17504](https://github.com/yldfi/yldfi-rs/commit/bb175041795086dae8b45af97db2c2b60ec7c7eb))
