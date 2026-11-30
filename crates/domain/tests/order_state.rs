//! Order lifecycle rules: only the documented forward transitions are allowed.

use ros_domain::{DomainError, OrderState};

#[test]
fn an_order_can_walk_the_full_happy_path() {
    assert!(OrderState::Draft.can_transition(OrderState::Submitted));
    assert!(OrderState::Submitted.can_transition(OrderState::Preparing));
    assert!(OrderState::Preparing.can_transition(OrderState::Ready));
    assert!(OrderState::Ready.can_transition(OrderState::Paid));

    let mut state = OrderState::Draft;
    for next in [
        OrderState::Submitted,
        OrderState::Preparing,
        OrderState::Ready,
        OrderState::Paid,
    ] {
        state = state.transition(next).expect("adjacent transition");
        assert_eq!(state, next);
    }
}

#[test]
fn skipping_states_is_rejected() {
    for (from, to) in [
        (OrderState::Draft, OrderState::Preparing),
        (OrderState::Draft, OrderState::Ready),
        (OrderState::Draft, OrderState::Paid),
        (OrderState::Submitted, OrderState::Ready),
        (OrderState::Submitted, OrderState::Paid),
        (OrderState::Preparing, OrderState::Paid),
    ] {
        assert!(!from.can_transition(to), "{from:?} -> {to:?}");
        assert!(matches!(
            from.transition(to),
            Err(DomainError::InvalidState(_))
        ));
    }
}

#[test]
fn going_backwards_is_rejected() {
    for (from, to) in [
        (OrderState::Submitted, OrderState::Draft),
        (OrderState::Preparing, OrderState::Submitted),
        (OrderState::Ready, OrderState::Preparing),
        (OrderState::Paid, OrderState::Ready),
        (OrderState::Paid, OrderState::Draft),
    ] {
        assert!(!from.can_transition(to), "{from:?} -> {to:?}");
        assert!(matches!(
            from.transition(to),
            Err(DomainError::InvalidState(_))
        ));
    }
}

#[test]
fn staying_in_the_same_state_is_rejected() {
    for state in [
        OrderState::Draft,
        OrderState::Submitted,
        OrderState::Preparing,
        OrderState::Ready,
        OrderState::Paid,
    ] {
        assert!(!state.can_transition(state));
        assert!(matches!(
            state.transition(state),
            Err(DomainError::InvalidState(_))
        ));
    }
}

#[test]
fn paid_is_terminal() {
    for next in [
        OrderState::Draft,
        OrderState::Submitted,
        OrderState::Preparing,
        OrderState::Ready,
        OrderState::Paid,
    ] {
        assert!(!OrderState::Paid.can_transition(next));
    }
}

#[test]
fn invalid_transition_error_names_both_states() {
    let Err(DomainError::InvalidState(message)) = OrderState::Draft.transition(OrderState::Paid)
    else {
        panic!("Draft -> Paid must be rejected");
    };

    assert!(message.contains("Draft"), "{message}");
    assert!(message.contains("Paid"), "{message}");
}
