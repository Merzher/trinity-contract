#![no_std]

mod errors;
mod events;
mod logic;
mod storage;
mod types;

pub use errors::ContractError;
pub use types::{ContractConfig, EscrowStatus, Permission, Role};
pub use types::{ContractConfig, EscrowStatus, MilestoneTerms};
pub use types::{ContractConfig, DealTerms, EscrowStatus};

use soroban_sdk::{contract, contractimpl, Address, Env};
use soroban_sdk::{contract, contractimpl, Env, Vec};

#[contract]
pub struct TrinityEscrow;

#[contractimpl]
impl TrinityEscrow {
    pub fn version(env: Env) -> u32 {
        logic::version(&env)
    }

    /// Returns whether a lifecycle state transition is allowed.
    pub fn can_transition(from: EscrowStatus, to: EscrowStatus) -> bool {
        from.can_transition_to(&to)
    }

    /// Returns the current versioned contract configuration.
    pub fn config(env: Env) -> ContractConfig {
        logic::config(&env)
    }

    /// Initializes the contract once with a creator and validated configuration.
    pub fn initialize(env: Env, creator: Address, config: ContractConfig) -> Result<(), ContractError> {
        logic::initialize(&env, &creator, &config)
    /// Initializes the contract with a creator and validated configuration.
    pub fn initialize(env: Env, creator: Address, config: ContractConfig) -> Result<(), ContractError> {
        logic::initialize(&env, &creator, &config)
    /// Returns whether a role is authorized for a permission.
    pub fn can_perform(role: Role, permission: Permission) -> bool {
        role.can(permission)
    /// Returns immutable milestone terms when they have been stored.
    pub fn milestone_terms(env: Env) -> Option<Vec<MilestoneTerms>> {
        logic::milestone_terms(&env)
    }

    /// Stores deal terms after validating milestone/metadata limits.
    /// Stores deal terms after validating milestone totals.
    /// Stores deal terms after validating amount values.
    /// Stores deal terms after validating the escrow asset and participants.
    /// Stores deal terms after validating participant addresses and role separation.
    pub fn set_deal_terms(env: Env, creator: Address, terms: DealTerms) -> Result<(), ContractError> {
        logic::set_deal_terms(&env, &creator, &terms)
    }

    /// Returns immutable deal terms when they have been stored.
    pub fn deal_terms(env: Env) -> Option<DealTerms> {
        logic::deal_terms(&env)
    }
}

#[cfg(test)]
mod test;
