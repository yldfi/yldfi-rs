<p align="center">
  <img src="../../logo-128.png" alt="yld_fi" width="128" height="128">
</p>

<h1 align="center">dllma</h1>

<p align="center">
  Unofficial Rust client for the <a href="https://defillama.com/">DefiLlama</a> API
</p>

<p align="center">
  <a href="https://crates.io/crates/dllma"><img src="https://img.shields.io/crates/v/dllma.svg" alt="crates.io"></a>
  <a href="https://opensource.org/license/mit"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="MIT License"></a>
</p>

## Features

- **TVL** - Protocol TVL data, chains, historical data
- **Coins** - Token prices, historical prices, charts
- **Yields** - DeFi yield data, pool APYs
- **Fees** - Protocol fees and revenue
- **Volumes** - DEX and protocol volumes
- **Stablecoins** - Stablecoin market data
- **Bridges** - Cross-chain bridge data (deprecated: DefiLlama retired these
  routes; use Metrics with the `bridges` dimension)
- **DAT** - Developer analytics tools (Pro)
- **Emissions** - Token emission schedules (Pro)
- **Metrics** - v2 charts and summaries for fees, volumes and other metrics at
  any scope, plus protocol TVL, treasury, oracle, fork and income statement
  data (Pro)
- **Equities** - Public companies: statements, prices, sectors, earnings (Pro)
- **Pre-IPO** - Private company valuations, raises and markets (Pro)
- **RWA** - Real-world asset AUM, aggregates and charts (Pro)

## Installation

```toml
[dependencies]
dllma = "0.2"
tokio = { version = "1", features = ["full"] }
```

## Quick Start

```rust
use dllma::Client;

#[tokio::main]
async fn main() -> Result<(), dllma::Error> {
    // Create a free-tier client
    let client = Client::new()?;

    // Get all protocols
    let protocols = client.tvl().protocols().await?;
    println!("Found {} protocols", protocols.len());

    // Get current ETH price
    use dllma::coins::Token;
    let tokens = vec![Token::coingecko("ethereum")];
    let prices = client.coins().current(&tokens).await?;

    Ok(())
}
```

## Pro API Access

Some endpoints require a Pro API key. Get one at [defillama.com/subscription](https://defillama.com/subscription).

```rust
// Create client with Pro API key
let client = Client::with_api_key("your-api-key")?;

// Or from environment variable
let client = Client::from_env()?; // reads DEFILLAMA_API_KEY

// Access Pro endpoints
let borrow = client.yields().pools_borrow().await?;
let lst = client.yields().lst_rates().await?;
```

Pro requests go to `https://pro-api.llama.fi/{API_KEY}/<path>`, following the
[Pro OpenAPI spec](https://github.com/DefiLlama/api-docs/blob/main/defillama-openapi-pro.json):
main-API endpoints are under `/api/...` (e.g. `/api/categories`,
`/api/emissions`, `/api/overview/derivatives`), yields under `/yields/v1/...`
(DefiLlama's frozen legacy format) and `/yields/v2/...` (`earn`, `earn_query`,
`earn_verified`, `borrow_markets`, `borrow_routes`, `loops` and their history
methods), ETFs under `/etfs/snapshot` / `/etfs/flows`, v2 charts and
metrics under `/api/v2/chart/...` and `/api/v2/metrics/...`
(`client.metrics()`), and `/equities/v1/...`, `/pre-ipo/v1/...` and
`/rwa/...` (`client.equities()`, `client.pre_ipo()`, `client.rwa()`).

```rust
use dllma::metrics::{Breakdown, Dimension, Scope};

// Daily revenue of one protocol, then its fees split by chain
let revenue = client.metrics()
    .chart(Dimension::Fees, &Scope::protocol("aave"), Some("dailyRevenue"))
    .await?;
let by_chain = client.metrics()
    .chart_breakdown(Dimension::Fees, &Scope::protocol("aave"), Breakdown::Chain, None)
    .await?;
```

The TVL, fees, volumes, coins and stablecoins methods use the free hosts even
with a key. `Config::with_api_key(key).pro_routes(true)` sends them to their
Pro mirrors (`/api/...`, `/coins/...`, `/stablecoins/...`) instead, with the
Pro plan's rate limits and credits. The removed
`/etfs/overview*`, `/etfs/history*` and `/yields/lsdRates` methods are
deprecated and return an error.

## Environment Variables

- `DEFILLAMA_API_KEY` - Your DefiLlama Pro API key (optional, for Pro endpoints)

## Terms of Service

This is an **unofficial** client. By using this library, you agree to comply with [DefiLlama's Terms of Service](https://defillama.com/terms).

## Disclaimer

This crate is not affiliated with or endorsed by DefiLlama.

## License

MIT
