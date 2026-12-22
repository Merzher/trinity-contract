use soroban_sdk::Env;

use crate::{events, storage};

pub fn version(env: &Env) -> u32 {
    let version = storage::get_version(env);
    events::version_read(env, version);
    version
}
