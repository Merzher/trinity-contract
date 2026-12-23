use super::*;
use soroban_sdk::Env;

#[test]
fn reports_contract_version() {
    let env = Env::default();
    let contract_id = env.register(TrinityEscrow, ());
    let client = TrinityEscrowClient::new(&env, &contract_id);

    assert_eq!(client.version(), 1);
}

#[test]
fn returns_default_config() {
    let env = Env::default();
    let contract_id = env.register(TrinityEscrow, ());
    let client = TrinityEscrowClient::new(&env, &contract_id);

    let cfg = client.config();
    assert_eq!(cfg.config_version, ContractConfig::CURRENT_VERSION);
    assert_eq!(cfg.fee_bps, 0);
    assert_eq!(cfg.paused, false);
}
