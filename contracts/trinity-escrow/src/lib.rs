#![no_std]

mod errors;
mod events;
mod logic;
mod storage;
mod types;

pub use errors::ContractError;
pub use types::EscrowStatus;

use soroban_sdk::{contract, contractimpl, Env};

#[contract]
pub struct TrinityEscrow;

#[contractimpl]
impl TrinityEscrow {
    pub fn version(env: Env) -> u32 {
        logic::version(&env)
    }
}

#[cfg(test)]
mod test;
