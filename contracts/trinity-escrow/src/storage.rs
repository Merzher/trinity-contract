use soroban_sdk::{Address, Env};

use crate::types::{ContractConfig, DealTerms, MilestoneTerms};

/// Storage key scheme
///
/// Instance storage (contract-wide, small/config state):
/// - `DataKey::Version`      -> `u32`                        : contract/schema version
/// - `DataKey::Config`       -> `ContractConfig`             : versioned contract configuration
/// - `DataKey::Creator`      -> `Address`                    : initializer/admin identity
/// - `DataKey::Initialized`  -> `bool`                       : one-time initialization guard
///
/// Persistent storage (deal-scoped, long-lived state):
/// - `DataKey::DealTerms`    -> `DealTerms`                  : immutable deal terms
/// - `DataKey::MilestoneTerms` -> `Vec<MilestoneTerms>`      : immutable milestone schedule/terms
///
/// Persistent entries are bumped on write/read helpers to keep deal data
/// available beyond the minimum TTL window.
#[soroban_sdk::contracttype]
#[derive(Clone)]
pub enum DataKey {
    Version,
    Config,
    Creator,
    Initialized,
    DealTerms,
    MilestoneTerms,
}

const PERSISTENT_BUMP_LEDGERS: u32 = 518_400; // ~30 days on 5s ledgers
const PERSISTENT_BUMP_THRESHOLD: u32 = 17_280; // ~1 day

fn bump_persistent(env: &Env, key: &DataKey) {
    env.storage()
        .persistent()
        .extend_ttl(key, PERSISTENT_BUMP_THRESHOLD, PERSISTENT_BUMP_LEDGERS);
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
}

pub fn set_deal_terms(env: &Env, terms: &DealTerms) {
    let key = DataKey::DealTerms;
    env.storage().persistent().set(&key, terms);
    bump_persistent(env, &key);
}

pub fn get_deal_terms(env: &Env) -> Option<DealTerms> {
    let key = DataKey::DealTerms;
    let value = env.storage().persistent().get(&key);
    if value.is_some() {
        bump_persistent(env, &key);
    }
    value
}

pub fn set_milestone_terms(env: &Env, terms: &soroban_sdk::Vec<MilestoneTerms>) {
    let key = DataKey::MilestoneTerms;
    env.storage().persistent().set(&key, terms);
    bump_persistent(env, &key);
}

pub fn get_milestone_terms(env: &Env) -> Option<soroban_sdk::Vec<MilestoneTerms>> {
    let key = DataKey::MilestoneTerms;
    let value = env.storage().persistent().get(&key);
    if value.is_some() {
        bump_persistent(env, &key);
    }
    value
}
