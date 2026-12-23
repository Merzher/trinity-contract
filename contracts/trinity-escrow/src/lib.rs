#![no_std]

mod errors;
mod events;
mod logic;
mod storage;
mod types;

pub use errors::ContractError;
pub use types::{ContractConfig, EscrowStatus};

use soroban_sdk::{contract, contractimpl, Env};

#[contract]
pub struct TrinityEscrow;

#[contractimpl]
impl TrinityEscrow {
    pub fn version(env: Env) -> u32 {
        logic::version(&env)
    }

    /// Returns the current versioned contract configuration.
    pub fn config(env: Env) -> ContractConfig {
        logic::config(&env)
    }
}

#[cfg(test)]
mod test;
