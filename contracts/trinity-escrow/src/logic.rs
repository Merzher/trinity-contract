use soroban_sdk::{Env, Vec};

use crate::{events, storage, types::ContractConfig, types::MilestoneTerms};

pub fn version(env: &Env) -> u32 {
    let version = storage::get_version(env);
    events::version_read(env, version);
    version
}

pub fn config(env: &Env) -> ContractConfig {
    storage::get_config(env)
}

pub fn milestone_terms(env: &Env) -> Option<Vec<MilestoneTerms>> {
    storage::get_milestone_terms(env)
}
