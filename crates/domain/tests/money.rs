use ros_domain::Money;

#[test]
fn adds_cents_without_precision_loss() {
    let sum = Money::from_cents(1_250).checked_add(Money::from_cents(75));
    assert_eq!(sum, Some(Money::from_cents(1_325)));
    assert_eq!(sum.unwrap().cents(), 1_325);
}

#[test]
fn zero_is_the_additive_identity() {
    assert_eq!(
        Money::ZERO.checked_add(Money::from_cents(42)),
        Some(Money::from_cents(42))
    );
    assert!(Money::ZERO.is_zero());
}

#[test]
fn rejects_overflow_instead_of_wrapping() {
    assert_eq!(
        Money::from_cents(i64::MAX).checked_add(Money::from_cents(1)),
        None
    );
}

#[test]
fn negative_amounts_are_visible_for_refunds() {
    assert!(Money::from_cents(-50).is_negative());
    assert!(!Money::from_cents(0).is_negative());
}
