//! Pure order pricing. Amounts are integer cents; no floating point is used.

use crate::{DomainError, Money};

/// Tax rate applied when a line does not specify one (no tax).
pub const DEFAULT_TAX_RATE_BPS: i32 = 0;

const BPS_DENOMINATOR: i64 = 10_000;
const MAX_TAX_RATE_BPS: i32 = 10_000;
const ROUNDING_OFFSET: i64 = BPS_DENOMINATOR / 2;

/// The subtotal, tax and grand total of one line or of a whole order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PriceBreakdown {
    pub subtotal: Money,
    pub tax: Money,
    pub total: Money,
}

impl PriceBreakdown {
    /// Totals of an empty order; also a convenient identity when folding lines.
    pub const ZERO: Self = Self {
        subtotal: Money::ZERO,
        tax: Money::ZERO,
        total: Money::ZERO,
    };
}

/// One line to price. `tax_rate_bps: None` means [`DEFAULT_TAX_RATE_BPS`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OrderLine {
    pub unit_price_cents: i64,
    pub quantity: i32,
    pub tax_rate_bps: Option<i32>,
}

impl OrderLine {
    /// A tax-free line.
    pub fn new(unit_price_cents: i64, quantity: i32) -> Self {
        Self {
            unit_price_cents,
            quantity,
            tax_rate_bps: None,
        }
    }

    /// A line with an explicit tax rate in basis points (0..=10_000).
    pub fn with_tax_rate(unit_price_cents: i64, quantity: i32, tax_rate_bps: i32) -> Self {
        Self {
            unit_price_cents,
            quantity,
            tax_rate_bps: Some(tax_rate_bps),
        }
    }
}

fn validate_quantity(quantity: i32) -> Result<(), DomainError> {
    if quantity <= 0 {
        Err(DomainError::InvalidState(format!(
            "quantity must be positive, got {quantity}"
        )))
    } else {
        Ok(())
    }
}

fn validate_tax_rate(tax_rate_bps: i32) -> Result<(), DomainError> {
    if !(0..=MAX_TAX_RATE_BPS).contains(&tax_rate_bps) {
        Err(DomainError::InvalidState(format!(
            "tax rate must be 0..={MAX_TAX_RATE_BPS} basis points, got {tax_rate_bps}"
        )))
    } else {
        Ok(())
    }
}

/// Divide by the basis-point denominator, rounding to the nearest cent with
/// ties away from zero. Every intermediate step is checked.
fn round_basis_points_half_up(numerator: i64) -> Result<i64, DomainError> {
    let adjusted = if numerator < 0 {
        numerator.checked_sub(ROUNDING_OFFSET)
    } else {
        numerator.checked_add(ROUNDING_OFFSET)
    }
    .ok_or(DomainError::AmountOverflow)?;

    Ok(adjusted / BPS_DENOMINATOR)
}

/// Price one line: `unit_price_cents * quantity`, plus tax at `tax_rate_bps`.
///
/// The rate is in basis points (100 bps = 1%). Invalid quantities or rates are
/// [`DomainError::InvalidState`]; arithmetic overflow is
/// [`DomainError::AmountOverflow`].
pub fn price_line(
    unit_price_cents: i64,
    quantity: i32,
    tax_rate_bps: i32,
) -> Result<PriceBreakdown, DomainError> {
    validate_quantity(quantity)?;
    validate_tax_rate(tax_rate_bps)?;

    let subtotal_cents = unit_price_cents
        .checked_mul(i64::from(quantity))
        .ok_or(DomainError::AmountOverflow)?;

    let tax_numerator = subtotal_cents
        .checked_mul(i64::from(tax_rate_bps))
        .ok_or(DomainError::AmountOverflow)?;
    let tax_cents = round_basis_points_half_up(tax_numerator)?;

    let subtotal = Money::from_cents(subtotal_cents);
    let tax = Money::from_cents(tax_cents);
    let total = subtotal
        .checked_add(tax)
        .ok_or(DomainError::AmountOverflow)?;

    Ok(PriceBreakdown {
        subtotal,
        tax,
        total,
    })
}

/// Price a whole order by pricing each line and summing the three totals with
/// checked arithmetic. An empty order costs nothing.
pub fn price_order(lines: &[OrderLine]) -> Result<PriceBreakdown, DomainError> {
    let mut totals = PriceBreakdown::ZERO;

    for line in lines {
        let priced = price_line(
            line.unit_price_cents,
            line.quantity,
            line.tax_rate_bps.unwrap_or(DEFAULT_TAX_RATE_BPS),
        )?;

        totals.subtotal = totals
            .subtotal
            .checked_add(priced.subtotal)
            .ok_or(DomainError::AmountOverflow)?;
        totals.tax = totals
            .tax
            .checked_add(priced.tax)
            .ok_or(DomainError::AmountOverflow)?;
        totals.total = totals
            .total
            .checked_add(priced.total)
            .ok_or(DomainError::AmountOverflow)?;
    }

    Ok(totals)
}
