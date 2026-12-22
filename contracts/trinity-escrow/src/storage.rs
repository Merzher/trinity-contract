use soroban_sdk::{contracttype, Env};

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Version,
}

pub fn set_version(env: &Env, version: u32) {
    env.storage().instance().set(&DataKey::Version, &version);
}

pub fn get_version(env: &Env) -> u32 {
    env.storage().instance().get(&DataKey::Version).unwrap_or(1)
}
