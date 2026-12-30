use soroban_sdk::{Address, Env};

use crate::{events, storage, types::ContractConfig, ContractError};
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

pub fn initialize(env: &Env, creator: &Address, config: &ContractConfig) -> Result<(), ContractError> {
    if storage::is_initialized(env) {
        return Err(ContractError::AlreadyInitialized);
    }

    creator.require_auth();

    if config.config_version != ContractConfig::CURRENT_VERSION || config.fee_bps > 10_000 {
        return Err(ContractError::InvalidConfiguration);
    }

    storage::set_creator(env, creator);
    storage::set_config(env, config);
    storage::set_version(env, ContractConfig::CURRENT_VERSION);
    storage::set_initialized(env);
    events::initialized(env, creator, config);
    Ok(())
pub fn authorize(role: Role, permission: Permission) -> Result<(), ContractError> {
    if role.can(permission) {
        Ok(())
    } else {
        Err(ContractError::Unauthorized)
    }
pub fn milestone_terms(env: &Env) -> Option<Vec<MilestoneTerms>> {
    storage::get_milestone_terms(env)
}

pub fn set_deal_terms(env: &Env, creator: &Address, terms: &DealTerms) -> Result<(), crate::ContractError> {
    creator.require_auth();
    terms.validate_limits()?;
    storage::set_deal_terms(env, terms);
    storage::set_milestone_terms(env, &terms.milestones);
    terms.validate()?;
    storage::set_deal_terms(env, terms);
    storage::set_milestone_terms(env, &terms.milestones);
    terms.validate_amounts()?;
    terms.validate()?;
    terms.validate_participants()?;
    storage::set_deal_terms(env, terms);
    Ok(())
}

pub fn deal_terms(env: &Env) -> Option<DealTerms> {
    storage::get_deal_terms(env)
}
