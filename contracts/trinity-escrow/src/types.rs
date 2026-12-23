use soroban_sdk::contracttype;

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
}
