test.rs

#![cfg(test)]
use super::*;
use soroban_sdk::{testutils::Address as _, token, Address, Env};

fn setup_test_env<'a>() -> (Env, ChainClashWagerClient<'a>, Address, token::Client<'a>, Address, Address) {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let player_1 = Address::generate(&env);
    let player_2 = Address::generate(&env);

    let contract_id = env.register_contract(None, ChainClashWager);
    let client = ChainClashWagerClient::new(&env, &contract_id);
    client.initialize(&admin);

    let token_id = env.register_stellar_asset_contract(Address::generate(&env));
    let token_admin = token::StellarAssetClient::new(&env, &token_id);
    let token_client = token::Client::new(&env, &token_id);

    token_admin.mint(&player_1, &1000);
    token_admin.mint(&player_2, &1000);

    (env, client, admin, token_client, player_1, player_2)
}

#[test]
fn test_1_happy_path_escrow_and_resolve() {
    let (env, client, admin, token_client, p1, p2) = setup_test_env();
    
    client.create_wager(&100, &p1, &p2, &token_client.address, &100);
    assert_eq!(token_client.balance(&p1), 900);
    assert_eq!(token_client.balance(&p2), 900);

    client.resolve_wager(&100, &p1);
    assert_eq!(token_client.balance(&p1), 1100);
    assert_eq!(token_client.balance(&p2), 900);
}

#[test]
#[should_panic(expected = "HostError: Error(Contract, #4)")]
fn test_2_edge_case_unauthorized_resolver() {
    let (env, client, _admin, token_client, p1, p2) = setup_test_env();
    
    client.create_wager(&101, &p1, &p2, &token_client.address, &100);
    
    // Attempting resolution using an unauthorized environment identity
    let random_attacker = Address::generate(&env);
    env.mock_auths(&[]); 
    client.resolve_wager(&101, &random_attacker);
}

#[test]
fn test_3_state_verification() {
    let (env, client, _admin, token_client, p1, p2) = setup_test_env();
    
    client.create_wager(&102, &p1, &p2, &token_client.address, &150);
    
    let match_state = client.get_match(&102);
    assert_eq!(match_state.player_1, p1);
    assert_eq!(match_state.player_2, p2);
    assert_eq!(match_state.entry_fee, 150);
    assert_eq!(match_state.is_resolved, false);
}

#[test]
#[should_panic(expected = "Match ID already exists")]
fn test_4_duplicate_match_id_fails() {
    let (env, client, _admin, token_client, p1, p2) = setup_test_env();
    
    client.create_wager(&103, &p1, &p2, &token_client.address, &50);
    client.create_wager(&103, &p1, &p2, &token_client.address, &50);
}

#[test]
#[should_panic(expected = "Winner must be a participant")]
fn test_5_invalid_winner_address_fails() {
    let (env, client, _admin, token_client, p1, p2) = setup_test_env();
    let rogue_address = Address::generate(&env);
    
    client.create_wager(&104, &p1, &p2, &token_client.address, &100);
    client.resolve_wager(&104, &rogue_address);
}