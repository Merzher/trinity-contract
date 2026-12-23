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

/// Versioned on-chain contract configuration.
///
/// `config_version` tracks the schema version of this structure so the
/// contract can migrate/extend configuration safely across upgrades.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContractConfig {
    pub config_version: u32,
    /// Basis points fee (e.g. 100 = 1%). Must be <= 10_000.
    pub fee_bps: u32,
    /// Whether new deals may be created.
    pub paused: bool,
}

impl ContractConfig {
    pub const CURRENT_VERSION: u32 = 1;

    pub fn default_v1() -> Self {
        Self {
            config_version: Self::CURRENT_VERSION,
            fee_bps: 0,
            paused: false,
        }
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
