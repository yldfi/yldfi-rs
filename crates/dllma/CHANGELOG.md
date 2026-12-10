# Changelog

## [0.3.3](https://github.com/yldfi/yldfi-rs/compare/dllma-v0.3.2...dllma-v0.3.3) (2026-12-10)


### Bug Fixes

* handle upstream API changes and a WAF false alarm in the weekly checks ([#348](https://github.com/yldfi/yldfi-rs/issues/348)) ([26bd046](https://github.com/yldfi/yldfi-rs/commit/26bd046e51281ed708a695c5f09bbf3ad38342f6))

## [0.3.2](https://github.com/yldfi/yldfi-rs/compare/dllma-v0.3.1...dllma-v0.3.2) (2026-11-17)


### Features

* **dllma:** add v2 chart/metrics, equities, pre-IPO and RWA Pro endpoints ([#257](https://github.com/yldfi/yldfi-rs/issues/257)) ([187295b](https://github.com/yldfi/yldfi-rs/commit/187295b094dc8f4fc09c672d5229a29ac2539b02))

## [0.3.1](https://github.com/yldfi/yldfi-rs/compare/dllma-v0.3.0...dllma-v0.3.1) (2026-11-16)


### Features

* **dllma:** add yields v2 methods and opt-in Pro routes for free endpoints ([#236](https://github.com/yldfi/yldfi-rs/issues/236)) ([7d70f50](https://github.com/yldfi/yldfi-rs/commit/7d70f502a18bf534fac0393d9de2a3164b6bebdd))

## [0.3.0](https://github.com/yldfi/yldfi-rs/compare/dllma-v0.2.2...dllma-v0.3.0) (2026-11-16)


### ⚠ BREAKING CHANGES

* **dllma:** `StablecoinDetail` has new public fields `current_chain_balances` and `chain_balances`, so struct literals that build it must set them.


### Bug Fixes

* **dllma:** read stablecoin detail balances and document chart span ([#223](https://github.com/yldfi/yldfi-rs/issues/223)) ([f26e5f9](https://github.com/yldfi/yldfi-rs/commit/f26e5f9f7a39bbb8d5e799c846442f0058200818))

## [0.2.2](https://github.com/yldfi/yldfi-rs/compare/dllma-v0.2.1...dllma-v0.2.2) (2026-11-09)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * yldfi-common bumped from 0.1.6 to 0.1.7

## [0.2.1](https://github.com/yldfi/yldfi-rs/compare/dllma-v0.2.0...dllma-v0.2.1) (2026-11-04)


### Bug Fixes

* **ethcli-mcp:** don't panic on non-ASCII lines; allow only known prefixes ([#163](https://github.com/yldfi/yldfi-rs/issues/163)) ([dcd5584](https://github.com/yldfi/yldfi-rs/commit/dcd558452efde85a87d4cf7eee074f46b609f908))
* **ethcli:** make the DefiLlama yields shutdown clear to users ([#160](https://github.com/yldfi/yldfi-rs/issues/160)) ([188d5af](https://github.com/yldfi/yldfi-rs/commit/188d5af9add06a924a76ae1da47f9567b6f1c993))

## [0.2.0](https://github.com/yldfi/yldfi-rs/compare/dllma-v0.1.5...dllma-v0.2.0) (2026-10-21)


### Bug Fixes

* **dllma:** ecosystem, bridges, emissions, DAT and yields shapes ([b72a755](https://github.com/yldfi/yldfi-rs/commit/b72a755c4ec34c831c50171cfde8ae9cdbe5811a))
* **dllma:** strip key from errors, fix batchHistorical, perps, dominance ([1de6b2f](https://github.com/yldfi/yldfi-rs/commit/1de6b2fec1eadcfd3db922b7ab0ba9002b01de5e))
* **dllma:** strip URLs (which hold the Pro API key) from transport errors ([f761980](https://github.com/yldfi/yldfi-rs/commit/f7619806c8cd56d8854608906cbc793354005400))
* handle dated upstream API changes (Etherscan, DefiLlama, Chainlink, Kong, CoW) ([b713e16](https://github.com/yldfi/yldfi-rs/commit/b713e1618c9a9ca3cd0d5d79cec0149c08498006))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * yldfi-common bumped from 0.1 to 0.1.6

## [0.1.5](https://github.com/yldfi/yldfi-rs/compare/dllma-v0.1.4...dllma-v0.1.5) (2026-09-25)


### Bug Fixes

* market-data aggregators, DefiLlama/CoinGecko parsing, ccxt workarounds, MCP errors ([#78](https://github.com/yldfi/yldfi-rs/issues/78)) ([25af322](https://github.com/yldfi/yldfi-rs/commit/25af322ecce9f7bc291a2b685c1666ed855ee383))
* migrate DEX/aggregator clients off deprecated endpoints (cowp, oinch, vlra, openoc, crv, cgko, dllma) ([#74](https://github.com/yldfi/yldfi-rs/issues/74)) ([1981119](https://github.com/yldfi/yldfi-rs/commit/19811196ca836fa14a4364c8c758895da8411347))

## [0.1.4](https://github.com/yldfi/yldfi-rs/compare/dllma-v0.1.3...dllma-v0.1.4) (2026-01-30)


### Bug Fixes

* update dllma doctest for new tvl type ([b0cfa1e](https://github.com/yldfi/yldfi-rs/commit/b0cfa1e64e4ee788db31347233e92c5bb0378f11))
* update Enso API client for new endpoints ([1c631e9](https://github.com/yldfi/yldfi-rs/commit/1c631e9eacc6d43813cd5d8160f37a0eb27706f1))

## [0.1.3](https://github.com/yldfi/yldfi-rs/compare/dllma-v0.1.2...dllma-v0.1.3) (2026-01-27)


### Features

* **sldt:** add Solodit vulnerability database client ([0593418](https://github.com/yldfi/yldfi-rs/commit/05934189ea2cce326caf7887d58669e883e641ca))

## [0.1.2](https://github.com/yldfi/yldfi-rs/compare/dllma-v0.1.1...dllma-v0.1.2) (2026-01-26)


### Features

* **ethcli:** add Uniswap V2/V3/V4 support and refactor API clients ([46df1e0](https://github.com/yldfi/yldfi-rs/commit/46df1e0b7bdf733f504b00931cd310ec429cc0c7))

## [0.1.1](https://github.com/yldfi/yldfi-rs/compare/dllma-v0.1.0...dllma-v0.1.1) (2026-01-17)


### Bug Fixes

* update remaining old crate names in doc examples ([b746668](https://github.com/yldfi/yldfi-rs/commit/b746668ee41c6e657b9d0b9efe557a88490e5355))
