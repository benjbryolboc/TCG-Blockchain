#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, token, Address, Env, Symbol};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    Admin,
    Match(u64),
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MatchWager {
    pub player_1: Address,
    pub player_2: Address,
    pub token: Address,
    pub entry_fee: i128,
    pub is_resolved: bool,
}

#[contract]
pub struct ChainClashWager;

#[contractimpl]
impl ChainClashWager {
    // Establishes the admin authority for authorizing game match results
    pub fn initialize(env: Env, admin: Address) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("Contract already initialized");
        }
        env.storage().instance().set(&DataKey::Admin, &admin);
    }

    // Opens a competitive match wager requiring exact token deposits from both players
    pub fn create_wager(
        env: Env,
        match_id: u64,
        p1: Address,
        p2: Address,
        token_addr: Address,
        fee: i128,
    ) {
        p1.require_auth();
        
        let key = DataKey::Match(match_id);
        if env.storage().instance().has(&key) {
            panic!("Match ID already exists");
        }

        let client = token::Client::new(&env, &token_addr);
        
        // Escrow funds from both players to fund the pool
        client.transfer(&p1, &env.current_contract_address(), &fee);
        client.transfer(&p2, &env.current_contract_address(), &fee);

        let wager = MatchWager {
            player_1: p1,
            player_2: p2,
            token: token_addr,
            entry_fee: fee,
            is_resolved: false,
        };

        env.storage().instance().set(&key, &wager);
    }

    // Allows the verified administrator to close the match and route the prize pool to the victor
    pub fn resolve_wager(env: Env, match_id: u64, winner: Address) {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();

        let key = DataKey::Match(match_id);
        if !env.storage().instance().has(&key) {
            panic!("Match does not exist");
        }

        let mut wager: MatchWager = env.storage().instance().get(&key).unwrap();
        if wager.is_resolved {
            panic!("Match already resolved");
        }

        if winner != wager.player_1 && winner != wager.player_2 {
            panic!("Winner must be a participant");
        }

        let total_prize = wager.entry_fee * 2;
        let client = token::Client::new(&env, &wager.token);
        
        // Distribute the escrowed prize pool entirely to the verified winner
        client.transfer(&env.current_contract_address(), &winner, &total_prize);

        wager.is_resolved = true;
        env.storage().instance().set(&key, &wager);
    }

    // Read-only method to fetch the exact registration details of an active or resolved match
    pub fn get_match(env: Env, match_id: u64) -> MatchWager {
        let key = DataKey::Match(match_id);
        env.storage().instance().get(&key).expect("Match entry missing")
    }
}