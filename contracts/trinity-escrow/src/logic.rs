use soroban_sdk::{Address, Env};

use crate::{events, storage, types::ContractConfig, ContractError};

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
}
