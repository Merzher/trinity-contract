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
fn allows_valid_lifecycle_transitions() {
fn returns_default_config() {
    let env = Env::default();
    let contract_id = env.register(TrinityEscrow, ());
    let client = TrinityEscrowClient::new(&env, &contract_id);

    assert!(client.can_transition(&EscrowStatus::Pending, &EscrowStatus::Funded));
    assert!(client.can_transition(&EscrowStatus::Funded, &EscrowStatus::Released));
    assert!(client.can_transition(&EscrowStatus::Funded, &EscrowStatus::Disputed));
    assert!(client.can_transition(&EscrowStatus::Disputed, &EscrowStatus::Released));
    assert!(client.can_transition(&EscrowStatus::Disputed, &EscrowStatus::Cancelled));
    assert!(client.can_transition(&EscrowStatus::Pending, &EscrowStatus::Cancelled));
}

#[test]
fn rejects_invalid_lifecycle_transitions() {
    let env = Env::default();
    let contract_id = env.register(TrinityEscrow, ());
    let client = TrinityEscrowClient::new(&env, &contract_id);

    assert!(!client.can_transition(&EscrowStatus::Pending, &EscrowStatus::Released));
    assert!(!client.can_transition(&EscrowStatus::Released, &EscrowStatus::Funded));
    assert!(!client.can_transition(&EscrowStatus::Cancelled, &EscrowStatus::Funded));
    assert!(!client.can_transition(&EscrowStatus::Disputed, &EscrowStatus::Funded));
    let cfg = client.config();
    assert_eq!(cfg.config_version, ContractConfig::CURRENT_VERSION);
    assert_eq!(cfg.fee_bps, 0);
    assert_eq!(cfg.paused, false);
}


#[test]
fn rejects_too_many_milestones() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(TrinityEscrow, ());
    let client = TrinityEscrowClient::new(&env, &contract_id);
    let creator = Address::generate(&env);
    let recipient = Address::generate(&env);
    let asset = Address::generate(&env);
    let mut milestones = Vec::new(&env);
    let mut i = 0;
    while i < 21 {
        milestones.push_back(MilestoneTerms { amount: 1, description_hash: BytesN::from_array(&env, &[i as u8;32]), due_date: 1 });
        i += 1;
    }
    let terms = DealTerms { creator: creator.clone(), recipient, asset, amount: 21, deadline: 10, milestones, metadata: BytesN::from_array(&env, &[9;32]) };
    let err = client.try_set_deal_terms(&creator, &terms).unwrap_err().unwrap();
    assert_eq!(err, ContractError::TooManyMilestones);
}
