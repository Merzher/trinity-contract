#![no_std]

use soroban_sdk::{contract, contractimpl, Env};

#[contract]
pub struct TrinityEscrow;

#[contractimpl]
impl TrinityEscrow {
    pub fn version(_env: Env) -> u32 {
        1
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn reports_contract_version() {
        let env = Env::default();
        let contract_id = env.register(TrinityEscrow, ());
        let client = TrinityEscrowClient::new(&env, &contract_id);

        assert_eq!(client.version(), 1);
    }
}
