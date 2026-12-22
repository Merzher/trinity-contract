use super::*;
use soroban_sdk::Env;

#[test]
fn reports_contract_version() {
    let env = Env::default();
    let contract_id = env.register(TrinityEscrow, ());
    let client = TrinityEscrowClient::new(&env, &contract_id);

    assert_eq!(client.version(), 1);
}
