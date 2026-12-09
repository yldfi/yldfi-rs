//! # llama
//!
//! Unofficial Rust client for the [DefiLlama API](https://defillama.com/).
//!
//! Provides access to `DeFi` protocol data including TVL, prices, yields, volumes,
//! fees, stablecoins, bridges, and more.
//!
//! ## Quick Start
//!
//! ```no_run
//! # async fn example() -> dllma::error::Result<()> {
//! use dllma::Client;
//!
//! // Create a free-tier client
//! let client = Client::new()?;
//!
//! // Get all protocols
//! let protocols = client.tvl().protocols().await?;
//! println!("Found {} protocols", protocols.len());
//!
//! // Get current ETH price
//! use dllma::coins::Token;
//! let tokens = vec![Token::coingecko("ethereum")];
//! let prices = client.coins().current(&tokens).await?;
//! # Ok(())
//! # }
//! ```
//!
//! ## Pro API Access
//!
//! Some endpoints require a Pro API key. Get one at <https://defillama.com/subscription>
//!
//! ```no_run
//! # async fn example() -> dllma::error::Result<()> {
//! use dllma::Client;
//!
//! // Create client with Pro API key
//! let client = Client::with_api_key("your-api-key")?;
//!
//! // Or from environment variable
//! let client = Client::from_env()?; // reads DEFILLAMA_API_KEY
//!
//! // Now you can access Pro endpoints
//! let yields = client.yields().pools().await?;
//! # Ok(())
//! # }
//! ```
//!
//! ## Available Modules
//!
//! ### Free Endpoints
//!
//! - [`tvl`] - Protocol TVL and chain data
//! - [`coins`] - Token prices (current, historical, charts)
//! - [`stablecoins`] - Stablecoin supply and dominance
//! - [`volumes`] - DEX and options trading volumes
//! - [`fees`] - Protocol fees and revenue
//!
//! ### Free and Pro Endpoints
//!
//! - [`yields`] - Yield pools and charts (free), lending rates, perps (Pro)
//! - [`bridges`] - Cross-chain bridge volumes and transactions (deprecated:
//!   DefiLlama retired these routes; use [`metrics`] with
//!   [`metrics::Dimension::Bridges`])
//! - [`ecosystem`] - Categories, forks, oracles, treasuries, hacks, raises
//! - [`emissions`] - Token unlock schedules
//! - [`etf`] - Bitcoin and Ethereum ETF data
//! - [`dat`] - Digital Asset Treasury (institutional holdings)
//!
//! ### Pro Endpoints
//!
//! - [`metrics`] - v2 charts and summaries: fees, volumes and other
//!   dimension metrics at any scope, protocol TVL, treasury, oracles, forks
//!   and income statements
//! - [`equities`] - Public companies: statements, prices, sectors, earnings
//! - [`pre_ipo`] - Private companies: valuations, raises, tradeable markets
//! - [`rwa`] - Real-world assets: AUM by chain, aggregates, charts

pub mod bridges;
pub mod client;
pub mod coins;
pub mod dat;
mod de;
pub mod ecosystem;
pub mod emissions;
pub mod equities;
pub mod error;
pub mod etf;
pub mod fees;
pub mod metrics;
pub mod pre_ipo;
pub mod rwa;
pub mod stablecoins;
#[cfg(test)]
mod test_server;
pub mod tvl;
pub mod volumes;
pub mod yields;

pub use client::{Client, Config};
pub use error::{Error, Result};
pub use yldfi_common::http::HttpClientConfig;
pub use yldfi_common::{with_retry, with_simple_retry, RetryConfig, RetryError, RetryableError};

/// Base URLs for the `DefiLlama` API
pub mod base_urls {
    /// Main API (TVL, protocols, fees, volumes) - Free tier
    pub const MAIN: &str = "https://api.llama.fi";
    /// Pro API (includes all endpoints)
    pub const PRO: &str = "https://pro-api.llama.fi";
    /// Coins/prices API
    pub const COINS: &str = "https://coins.llama.fi";
    /// Stablecoins API
    pub const STABLECOINS: &str = "https://stablecoins.llama.fi";
    /// Yields API (free tier)
    pub const YIELDS: &str = "https://yields.llama.fi";
}

/// Create a default `DefiLlama` config (free tier)
#[must_use]
pub fn default_config() -> Config {
    Config::default()
}

/// Create a config with a Pro API key
#[must_use]
pub fn config_with_api_key(api_key: impl Into<String>) -> Config {
    Config::with_api_key(api_key)
}

impl Client {
    /// Access TVL and protocol data endpoints
    ///
    /// # Example
    ///
    /// ```no_run
    /// # async fn example() -> dllma::error::Result<()> {
    /// let client = dllma::Client::new()?;
    /// let protocols = client.tvl().protocols().await?;
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn tvl(&self) -> tvl::TvlApi<'_> {
        tvl::TvlApi::new(self)
    }

    /// Access coin/price endpoints
    ///
    /// # Example
    ///
    /// ```no_run
    /// # async fn example() -> dllma::error::Result<()> {
    /// use dllma::coins::Token;
    /// let client = dllma::Client::new()?;
    /// let prices = client.coins().current(&[Token::coingecko("ethereum")]).await?;
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn coins(&self) -> coins::CoinsApi<'_> {
        coins::CoinsApi::new(self)
    }

    /// Access stablecoin endpoints
    ///
    /// # Example
    ///
    /// ```no_run
    /// # async fn example() -> dllma::error::Result<()> {
    /// let client = dllma::Client::new()?;
    /// let stables = client.stablecoins().list().await?;
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn stablecoins(&self) -> stablecoins::StablecoinsApi<'_> {
        stablecoins::StablecoinsApi::new(self)
    }

    /// Access trading volume endpoints (DEX, Options, Derivatives)
    ///
    /// # Example
    ///
    /// ```no_run
    /// # async fn example() -> dllma::error::Result<()> {
    /// let client = dllma::Client::new()?;
    /// let dex_volume = client.volumes().dex_overview().await?;
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn volumes(&self) -> volumes::VolumesApi<'_> {
        volumes::VolumesApi::new(self)
    }

    /// Access fees and revenue endpoints
    ///
    /// # Example
    ///
    /// ```no_run
    /// # async fn example() -> dllma::error::Result<()> {
    /// let client = dllma::Client::new()?;
    /// let fees = client.fees().overview().await?;
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn fees(&self) -> fees::FeesApi<'_> {
        fees::FeesApi::new(self)
    }

    /// Access yield farming and lending endpoints
    ///
    /// Some endpoints are free (`pools`, `chart`), others require Pro API key.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # async fn example() -> dllma::error::Result<()> {
    /// let client = dllma::Client::new()?;
    /// let pools = client.yields().pools().await?;
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn yields(&self) -> yields::YieldsApi<'_> {
        yields::YieldsApi::new(self)
    }

    /// Access bridge endpoints (Pro)
    ///
    /// **Requires Pro API key**
    ///
    /// DefiLlama retired the `/bridges/*` routes these methods call (they
    /// left the Pro API spec in November 2026). Use [`Client::metrics`] with
    /// [`metrics::Dimension::Bridges`] for bridge volumes and transfer counts.
    /// The numeric bridge ids of the old routes do not map to the v2 protocol
    /// slugs; list those with `client.metrics()` for the `bridges` dimension.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # async fn example() -> dllma::error::Result<()> {
    /// let client = dllma::Client::with_api_key("your-key")?;
    /// let bridges = client.bridges().list().await?;
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    #[deprecated(
        note = "DefiLlama retired the /bridges/* routes; use `metrics()` with `Dimension::Bridges`"
    )]
    pub fn bridges(&self) -> bridges::BridgesApi<'_> {
        bridges::BridgesApi::new(self)
    }

    /// Access ecosystem data endpoints (Pro)
    ///
    /// **Requires Pro API key**
    ///
    /// # Example
    ///
    /// ```no_run
    /// # async fn example() -> dllma::error::Result<()> {
    /// let client = dllma::Client::with_api_key("your-key")?;
    /// let hacks = client.ecosystem().hacks().await?;
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn ecosystem(&self) -> ecosystem::EcosystemApi<'_> {
        ecosystem::EcosystemApi::new(self)
    }

    /// Access token emissions/unlock endpoints (Pro)
    ///
    /// **Requires Pro API key**
    ///
    /// # Example
    ///
    /// ```no_run
    /// # async fn example() -> dllma::error::Result<()> {
    /// let client = dllma::Client::with_api_key("your-key")?;
    /// let emissions = client.emissions().list().await?;
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn emissions(&self) -> emissions::EmissionsApi<'_> {
        emissions::EmissionsApi::new(self)
    }

    /// Access ETF data endpoints (Pro)
    ///
    /// **Requires Pro API key**
    ///
    /// # Example
    ///
    /// ```no_run
    /// # async fn example() -> dllma::error::Result<()> {
    /// let client = dllma::Client::with_api_key("your-key")?;
    /// let etfs = client.etf().snapshot().await?;
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn etf(&self) -> etf::EtfApi<'_> {
        etf::EtfApi::new(self)
    }

    /// Access Digital Asset Treasury (DAT) endpoints (Pro)
    ///
    /// **Requires Pro API key**
    ///
    /// # Example
    ///
    /// ```no_run
    /// # async fn example() -> dllma::error::Result<()> {
    /// let client = dllma::Client::with_api_key("your-key")?;
    /// let institutions = client.dat().institutions().await?;
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn dat(&self) -> dat::DatApi<'_> {
        dat::DatApi::new(self)
    }

    /// Access v2 chart and metrics endpoints (Pro)
    ///
    /// **Requires Pro API key**
    ///
    /// # Example
    ///
    /// ```no_run
    /// # async fn example() -> dllma::error::Result<()> {
    /// use dllma::metrics::{Dimension, Scope};
    /// let client = dllma::Client::with_api_key("your-key")?;
    /// let fees = client.metrics().chart(Dimension::Fees, &Scope::All, None).await?;
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn metrics(&self) -> metrics::MetricsApi<'_> {
        metrics::MetricsApi::new(self)
    }

    /// Access public company (equities) endpoints (Pro)
    ///
    /// **Requires Pro API key**
    ///
    /// # Example
    ///
    /// ```no_run
    /// # async fn example() -> dllma::error::Result<()> {
    /// let client = dllma::Client::with_api_key("your-key")?;
    /// let summary = client.equities().summary("AAPL", "US").await?;
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn equities(&self) -> equities::EquitiesApi<'_> {
        equities::EquitiesApi::new(self)
    }

    /// Access pre-IPO company endpoints (Pro)
    ///
    /// **Requires Pro API key**
    ///
    /// # Example
    ///
    /// ```no_run
    /// # async fn example() -> dllma::error::Result<()> {
    /// let client = dllma::Client::with_api_key("your-key")?;
    /// let companies = client.pre_ipo().companies().await?;
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn pre_ipo(&self) -> pre_ipo::PreIpoApi<'_> {
        pre_ipo::PreIpoApi::new(self)
    }

    /// Access real-world asset (RWA) endpoints (Pro)
    ///
    /// **Requires Pro API key**
    ///
    /// # Example
    ///
    /// ```no_run
    /// # async fn example() -> dllma::error::Result<()> {
    /// let client = dllma::Client::with_api_key("your-key")?;
    /// let stats = client.rwa().stats().await?;
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn rwa(&self) -> rwa::RwaApi<'_> {
        rwa::RwaApi::new(self)
    }
}
