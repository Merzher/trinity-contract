use soroban_sdk::Env;

use crate::types::{ContractConfig, DealTerms};

#[soroban_sdk::contracttype]
#[derive(Clone)]
pub enum DataKey {
    Version,
    Config,
    DealTerms,
}

pub fn set_version(env: &Env, version: u32) {
    env.storage().instance().set(&DataKey::Version, &version);
}

pub fn get_version(env: &Env) -> u32 {
    env.storage().instance().get(&DataKey::Version).unwrap_or(1)
}

pub fn set_config(env: &Env, config: &ContractConfig) {
    env.storage().instance().set(&DataKey::Config, config);
}

pub fn get_config(env: &Env) -> ContractConfig {
    env.storage()
        .instance()
        .get(&DataKey::Config)
        .unwrap_or_else(ContractConfig::default_v1)
}

pub fn set_deal_terms(env: &Env, terms: &DealTerms) {
    env.storage().instance().set(&DataKey::DealTerms, terms);
}

pub fn get_deal_terms(env: &Env) -> Option<DealTerms> {
    env.storage().instance().get(&DataKey::DealTerms)
}
