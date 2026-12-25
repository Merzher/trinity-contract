use soroban_sdk::{Env, Vec};

use crate::{events, storage, types::ContractConfig, types::Permission, types::Role, ContractError};
use crate::{events, storage, types::ContractConfig, types::MilestoneTerms};
use crate::{events, storage, types::ContractConfig, types::DealTerms};

pub fn version(env: &Env) -> u32 {
    let version = storage::get_version(env);
    events::version_read(env, version);
    version
}

pub fn config(env: &Env) -> ContractConfig {
    storage::get_config(env)
}

pub fn authorize(role: Role, permission: Permission) -> Result<(), ContractError> {
    if role.can(permission) {
        Ok(())
    } else {
        Err(ContractError::Unauthorized)
    }
pub fn milestone_terms(env: &Env) -> Option<Vec<MilestoneTerms>> {
    storage::get_milestone_terms(env)
pub fn deal_terms(env: &Env) -> Option<DealTerms> {
    storage::get_deal_terms(env)
}
