#![no_std]

mod errors;
mod events;
mod logic;
mod storage;
mod types;

pub use errors::ContractError;
pub use types::{ContractConfig, EscrowStatus};

use soroban_sdk::{contract, contractimpl, Address, Env};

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
    }
}

#[cfg(test)]
mod test;
