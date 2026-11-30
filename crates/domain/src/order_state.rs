//! The order lifecycle. Transitions are strictly forward and adjacent.

use crate::DomainError;

/// The stages an order passes through, from creation to payment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OrderState {
    Draft,
    Submitted,
    Preparing,
    Ready,
    Paid,
}

impl OrderState {
    /// Stable value stored in the database.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Submitted => "submitted",
            Self::Preparing => "preparing",
            Self::Ready => "ready",
            Self::Paid => "paid",
        }
    }

    /// Parse the stable value stored in the database.
    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|state| state.as_str() == value)
    }

    /// Every state, in lifecycle order.
    pub const ALL: [Self; 5] = [
        Self::Draft,
        Self::Submitted,
        Self::Preparing,
        Self::Ready,
        Self::Paid,
    ];

    /// Whether `self -> next` is one of the allowed adjacent transitions.
    pub fn can_transition(self, next: Self) -> bool {
        matches!(
            (self, next),
            (Self::Draft, Self::Submitted)
                | (Self::Submitted, Self::Preparing)
                | (Self::Preparing, Self::Ready)
                | (Self::Ready, Self::Paid)
        )
    }

    /// Move to `next` if the transition is allowed; otherwise describe the
    /// rejected transition in an [`DomainError::InvalidState`].
    pub fn transition(self, next: Self) -> Result<Self, DomainError> {
        if self.can_transition(next) {
            Ok(next)
        } else {
            Err(DomainError::InvalidState(format!(
                "{self:?} -> {next:?} is not a valid order state transition"
            )))
        }
    }
}

/// Free-function form of [`OrderState::can_transition`].
pub fn can_transition(from: OrderState, to: OrderState) -> bool {
    from.can_transition(to)
}

/// Free-function form of [`OrderState::transition`].
pub fn transition(from: OrderState, to: OrderState) -> Result<OrderState, DomainError> {
    from.transition(to)
}
