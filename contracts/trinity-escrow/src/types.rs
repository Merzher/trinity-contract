use soroban_sdk::contracttype;

/// On-chain lifecycle state for an escrow deal.
#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum EscrowStatus {
    /// Deal created but not fully funded.
    Pending = 0,
    /// Funds locked in escrow.
    Funded = 1,
    /// All escrowed funds released to the provider.
    Released = 2,
    /// Funds returned/cancelled per allowed rules.
    Cancelled = 3,
    /// A dispute is active; resolution required.
    Disputed = 4,
}

impl EscrowStatus {
    /// Returns the allowed next states from the current state.
    ///
    /// Lifecycle (happy path):
    ///   Pending -> Funded -> Released
    ///
    /// Cancellation:
    ///   Pending -> Cancelled
    ///   Funded  -> Cancelled (only when contract rules permit, e.g. mutual/refund path)
    ///
    /// Disputes:
    ///   Funded   -> Disputed
    ///   Disputed -> Released | Cancelled (resolution)
    ///
    /// Terminal states: Released, Cancelled.
    pub fn can_transition_to(&self, next: &EscrowStatus) -> bool {
        matches!(
            (self, next),
            (EscrowStatus::Pending, EscrowStatus::Funded)
                | (EscrowStatus::Pending, EscrowStatus::Cancelled)
                | (EscrowStatus::Funded, EscrowStatus::Released)
                | (EscrowStatus::Funded, EscrowStatus::Cancelled)
                | (EscrowStatus::Funded, EscrowStatus::Disputed)
                | (EscrowStatus::Disputed, EscrowStatus::Released)
                | (EscrowStatus::Disputed, EscrowStatus::Cancelled)
        )
    }

    pub fn is_terminal(&self) -> bool {
        matches!(self, EscrowStatus::Released | EscrowStatus::Cancelled)
    }
}
