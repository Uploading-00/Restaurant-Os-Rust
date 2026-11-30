//! Pure domain logic for the Rust rewrite. No framework or database dependencies here.

use thiserror::Error;

pub mod money;
pub mod order_state;
pub mod pricing;

pub use money::Money;
pub use order_state::{OrderState, can_transition, transition};
pub use pricing::{DEFAULT_TAX_RATE_BPS, OrderLine, PriceBreakdown, price_line, price_order};

/// Errors produced by domain rules, independent of transport or persistence.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum DomainError {
    #[error("amount overflowed or underflowed")]
    AmountOverflow,
    #[error("invalid domain state: {0}")]
    InvalidState(String),
}
