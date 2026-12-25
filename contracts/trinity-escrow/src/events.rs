use soroban_sdk::{symbol_short, Address, Env};

use crate::types::ContractConfig;

pub fn version_read(env: &Env, version: u32) {
    env.events().publish((symbol_short!("version"),), version);
}

pub fn initialized(env: &Env, creator: &Address, config: &ContractConfig) {
    env.events().publish(
        (symbol_short!("init"), creator.clone()),
        (config.config_version, config.fee_bps, config.paused),
    );
}
