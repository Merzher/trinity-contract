use soroban_sdk::{contracttype, Address, String, Vec};

/// On-chain lifecycle state for an escrow deal.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EscrowStatus {
    Pending,
    Funded,
    Released,
    Cancelled,
    Disputed,
}

/// Participant roles in a deal.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Participants {
    pub client: Address,
    pub provider: Address,
    /// Optional arbitrator allowed to resolve disputes.
    pub arbitrator: Option<Address>,
}

/// Supported escrow asset identifier.
///
/// Soroban token contracts are identified by their contract address.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AssetId {
    pub token: Address,
}

/// A single milestone within a deal.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Milestone {
    pub id: u32,
    pub title: String,
    pub amount: i128,
    pub released: bool,
}

/// Core deal record stored by the escrow contract.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Deal {
    pub id: u64,
    pub participants: Participants,
    pub asset: AssetId,
    pub total_amount: i128,
    pub milestones: Vec<Milestone>,
    pub status: EscrowStatus,
}
