use soroban_sdk::{Address, Env};
use soroban_sdk::{Env, Vec};

use crate::types::{ContractConfig, MilestoneTerms};
use soroban_sdk::Env;

use crate::types::{ContractConfig, DealTerms};

#[soroban_sdk::contracttype]
#[derive(Clone)]
pub enum DataKey {
    Version,
    Config,
    Creator,
    Initialized,
    MilestoneTerms,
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

pub fn set_creator(env: &Env, creator: &Address) {
    env.storage().instance().set(&DataKey::Creator, creator);
}

pub fn is_initialized(env: &Env) -> bool {
    env.storage().instance().has(&DataKey::Initialized)
}

pub fn set_initialized(env: &Env) {
    env.storage().instance().set(&DataKey::Initialized, &true);
pub fn set_milestone_terms(env: &Env, terms: &Vec<MilestoneTerms>) {
    env.storage().instance().set(&DataKey::MilestoneTerms, terms);
}

pub fn get_milestone_terms(env: &Env) -> Option<Vec<MilestoneTerms>> {
    env.storage().instance().get(&DataKey::MilestoneTerms)
pub fn set_deal_terms(env: &Env, terms: &DealTerms) {
    env.storage().instance().set(&DataKey::DealTerms, terms);
}

pub fn get_deal_terms(env: &Env) -> Option<DealTerms> {
    env.storage().instance().get(&DataKey::DealTerms)
}
