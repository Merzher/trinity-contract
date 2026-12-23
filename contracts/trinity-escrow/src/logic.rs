use soroban_sdk::Env;

use crate::{events, storage, types::ContractConfig};

pub fn version(env: &Env) -> u32 {
    let version = storage::get_version(env);
    events::version_read(env, version);
    version
}

pub fn config(env: &Env) -> ContractConfig {
    storage::get_config(env)
}
