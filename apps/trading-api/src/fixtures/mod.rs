//! Read-only synthetic fixture routes.
//!
//! These types are a local product slice. They are not canonical trading
//! contracts, not broker instruments, and not market prices. The handlers do
//! not read PostgreSQL, the filesystem, or any network service.

mod catalog;
mod http;
mod series;

pub(crate) use http::{instrument_candles, list_instruments};
