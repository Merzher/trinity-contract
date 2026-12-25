#![no_std]

mod errors;
mod events;
mod logic;
mod storage;
mod types;

pub use errors::ContractError;
pub use types::{ContractConfig, EscrowStatus, Permission, Role};

use soroban_sdk::{contract, contractimpl, Env};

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

    /// Returns whether a role is authorized for a permission.
    pub fn can_perform(role: Role, permission: Permission) -> bool {
        role.can(permission)
    }
}

#[cfg(test)]
mod test;
