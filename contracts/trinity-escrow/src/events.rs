use soroban_sdk::{symbol_short, Env};

pub fn version_read(env: &Env, version: u32) {
    env.events().publish((symbol_short!("version"),), version);
}
