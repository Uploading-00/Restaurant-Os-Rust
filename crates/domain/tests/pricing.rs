//! Pricing rules: integer cents, checked arithmetic, configurable tax.

use ros_domain::{
    DEFAULT_TAX_RATE_BPS, DomainError, Money, OrderLine, PriceBreakdown, price_line, price_order,
};

#[test]
fn line_subtotal_is_unit_price_times_quantity() {
    let priced = price_line(1_250, 3, 0).expect("a tax-free line should price");

    assert_eq!(
        priced,
        PriceBreakdown {
            subtotal: Money::from_cents(3_750),
            tax: Money::ZERO,
            total: Money::from_cents(3_750),
        }
    );
}

#[test]
fn default_tax_rate_is_zero() {
    assert_eq!(DEFAULT_TAX_RATE_BPS, 0);
    assert_eq!(OrderLine::new(500, 2).tax_rate_bps, None);
    assert_eq!(
        price_order(&[OrderLine::new(500, 2)]).expect("tax-free order"),
        price_line(500, 2, 0).expect("tax-free line")
    );
}

#[test]
fn tax_rate_is_configurable_in_basis_points() {
    let priced = price_line(1_000, 1, 1_500).expect("a 15% line should price");

    assert_eq!(priced.subtotal, Money::from_cents(1_000));
    assert_eq!(priced.tax, Money::from_cents(150));
    assert_eq!(priced.total, Money::from_cents(1_150));
}

#[test]
fn tax_rounds_half_up_on_integer_cents() {
    // 0.5 cents rounds up, and 1.5 cents rounds up too.
    assert_eq!(
        price_line(1, 1, 5_000).expect("50% of one cent").tax,
        Money::from_cents(1)
    );
    assert_eq!(
        price_line(3, 1, 5_000).expect("50% of three cents").tax,
        Money::from_cents(2)
    );
    // Below the half mark rounds down; no floating point is involved.
    assert_eq!(
        price_line(1, 1, 4_999).expect("just under half a cent").tax,
        Money::ZERO
    );
}

#[test]
fn maximum_tax_rate_is_allowed() {
    let priced = price_line(700, 2, 10_000).expect("100% is a valid rate");

    assert_eq!(priced.subtotal, Money::from_cents(1_400));
    assert_eq!(priced.tax, Money::from_cents(1_400));
    assert_eq!(priced.total, Money::from_cents(2_800));
}

#[test]
fn order_totals_sum_all_lines() {
    let lines = [
        OrderLine::new(1_250, 2),
        OrderLine::with_tax_rate(1_000, 1, 1_500),
    ];

    let priced = price_order(&lines).expect("both lines are valid");

    assert_eq!(priced.subtotal, Money::from_cents(3_500));
    assert_eq!(priced.tax, Money::from_cents(150));
    assert_eq!(priced.total, Money::from_cents(3_650));
}

#[test]
fn an_empty_order_costs_nothing() {
    assert_eq!(
        price_order(&[]).expect("an empty order is valid"),
        PriceBreakdown {
            subtotal: Money::ZERO,
            tax: Money::ZERO,
            total: Money::ZERO,
        }
    );
}

#[test]
fn non_positive_quantities_are_invalid() {
    for quantity in [0, -1] {
        assert!(matches!(
            price_line(100, quantity, 0),
            Err(DomainError::InvalidState(_))
        ));
    }
}

#[test]
fn tax_rates_outside_basis_point_range_are_invalid() {
    for rate in [-1, 10_001] {
        assert!(matches!(
            price_line(100, 1, rate),
            Err(DomainError::InvalidState(_))
        ));
    }
}

#[test]
fn multiplication_overflow_is_rejected_instead_of_wrapping() {
    assert_eq!(price_line(i64::MAX, 2, 0), Err(DomainError::AmountOverflow));
}

#[test]
fn tax_arithmetic_overflow_is_rejected() {
    // The tax multiplication itself overflows.
    assert_eq!(
        price_line(i64::MAX, 1, 10_000),
        Err(DomainError::AmountOverflow)
    );
    // A larger rate can overflow the tax multiplication itself.
    assert_eq!(
        price_line(5_000_000_000_000_000_000, 1, 10_000),
        Err(DomainError::AmountOverflow)
    );
    // Here the tax fits, but adding it to the subtotal does not.
    assert_eq!(
        price_line(9_223_000_000_000_000_000, 1, 1),
        Err(DomainError::AmountOverflow)
    );
}

#[test]
fn order_sum_overflow_is_rejected() {
    let lines = [OrderLine::new(i64::MAX, 1), OrderLine::new(1, 1)];

    assert_eq!(price_order(&lines), Err(DomainError::AmountOverflow));
}
