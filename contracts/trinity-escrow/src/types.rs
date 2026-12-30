use soroban_sdk::{contracttype, Address, BytesN, String, Vec};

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

/// Authorized roles in the escrow contract.
#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Role {
    Creator = 0,
    Recipient = 1,
    Arbitrator = 2,
}

/// Actions that can be guarded by role permissions.
#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Permission {
    InitializeDeal = 0,
    FundDeal = 1,
    ReleaseMilestone = 2,
    RaiseDispute = 3,
    ResolveDispute = 4,
    CancelDeal = 5,
}

impl Role {
    pub fn can(self, permission: Permission) -> bool {
        matches!(
            (self, permission),
            (Role::Creator, Permission::InitializeDeal)
                | (Role::Creator, Permission::FundDeal)
                | (Role::Creator, Permission::ReleaseMilestone)
                | (Role::Creator, Permission::RaiseDispute)
                | (Role::Creator, Permission::CancelDeal)
                | (Role::Recipient, Permission::RaiseDispute)
                | (Role::Recipient, Permission::CancelDeal)
                | (Role::Arbitrator, Permission::ResolveDispute)
        )
    }
/// Immutable milestone terms for an escrow deal.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MilestoneTerms {
    pub amount: i128,
    pub description_hash: BytesN<32>,
    pub due_date: u64,
/// Immutable deal terms defined at escrow creation.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DealTerms {
    pub creator: Address,
    pub recipient: Address,
    pub asset: Address,
    pub amount: i128,
    pub deadline: u64,
    pub milestones: Vec<MilestoneTerms>,
    pub metadata: BytesN<32>,
}

impl DealTerms {
    pub const MAX_MILESTONES: u32 = 20;

    pub fn validate_limits(&self) -> Result<(), crate::ContractError> {
        if self.milestones.is_empty() {
            return Err(crate::ContractError::InvalidMilestone);
        }
        if self.milestones.len() > Self::MAX_MILESTONES {
            return Err(crate::ContractError::TooManyMilestones);
        }
        // metadata is fixed-size (32 bytes hash/reference) to bound on-chain storage.
        let _ = self.metadata;
        Ok(())
    }
}

impl DealTerms {
    pub fn validate(&self) -> Result<(), crate::ContractError> {
        if self.amount <= 0 {
            return Err(crate::ContractError::InvalidAmount);
        }
        if self.milestones.is_empty() {
            return Err(crate::ContractError::InvalidMilestone);
        }

        let mut sum: i128 = 0;
        let mut i: u32 = 0;
        while i < self.milestones.len() {
            let m = self.milestones.get(i).ok_or(crate::ContractError::InvalidMilestone)?;
            if m.amount <= 0 {
                return Err(crate::ContractError::InvalidAmount);
            }
            sum = sum.checked_add(m.amount).ok_or(crate::ContractError::InvalidAmount)?;
            i += 1;
        }

        if sum != self.amount {
            return Err(crate::ContractError::InvalidMilestone);
        }
        Ok(())
    }
}

impl DealTerms {
    pub fn validate_amounts(&self) -> Result<(), crate::ContractError> {
        if self.amount <= 0 {
            return Err(crate::ContractError::InvalidAmount);
    pub fn validate(&self) -> Result<(), crate::ContractError> {
        if self.creator == self.recipient {
            return Err(crate::ContractError::InvalidAddress);
        }
        // Supported escrow assets are represented by Stellar/Soroban token contract addresses.
        // Reject configurations where the asset is not distinct from participants.
        if self.asset == self.creator || self.asset == self.recipient {
            return Err(crate::ContractError::InvalidAsset);
    pub fn validate_participants(&self) -> Result<(), crate::ContractError> {
        if self.creator == self.recipient {
            return Err(crate::ContractError::InvalidAddress);
        }
        if self.asset == self.creator || self.asset == self.recipient {
            return Err(crate::ContractError::InvalidAddress);
        }
        Ok(())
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
