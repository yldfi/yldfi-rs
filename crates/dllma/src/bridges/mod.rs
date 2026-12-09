//! Cross-chain bridge data (Pro)
//!
//! Access bridge volumes, transactions, and cross-chain flow data.
//!
//! **All endpoints require a Pro API key.**
//!
//! **Deprecated:** DefiLlama retired the `/bridges/*` routes and removed them
//! from the Pro API spec in November 2026. Use [`crate::metrics`] with
//! [`crate::metrics::Dimension::Bridges`] instead (`/api/v2/metrics/bridges`,
//! `/api/v2/chart/bridges/...`). The old numeric bridge ids do not map to the
//! v2 protocol slugs.

mod api;
mod types;

pub use api::{BridgesApi, DEFAULT_TRANSACTIONS_LIMIT};
pub use types::*;
