#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Env, String, Symbol, Vec};

// --- DATA STRUCTURES ---

#[contracttype]
#[derive(Clone, Debug)]
pub struct Workout {
    pub id: u64,
    pub exercise: String,
    pub weight: u32,
    pub reps: u32,
}

#[contracttype]
#[derive(Clone, Debug)]
pub struct PersonalRecord {
    pub exercise: String,
    pub max_weight: u32,
}

// --- STORAGE REPOSITORY ---

mod repo {
    use super::*;
    pub const LOG: Symbol = symbol_short!("LOG");
    pub const PRS: Symbol = symbol_short!("PRS");
}

// --- CONTRACT IMPLEMENTATION ---

#[contract]
pub struct IronLedger;

#[contractimpl]
impl IronLedger {

    /**
     * Log a completed workout set to the decentralized ledger.
     */
    pub fn log_set(env: Env, exercise: String, weight: u32, reps: u32) -> u64 {
        let mut history: Vec<Workout> = env.storage().instance().get(&repo::LOG).unwrap_or(Vec::new(&env));
        let id = env.prng().gen::<u64>();

        history.push_back(Workout { id, exercise: exercise.clone(), weight, reps });
        env.storage().instance().set(&repo::LOG, &history);

        Self::check_and_update_pr(env, exercise, weight);
        id
    }

    /**
     * Internal helper to update Personal Records if new weight is higher.
     */
    fn check_and_update_pr(env: Env, exercise: String, weight: u32) {
        let mut prs: Vec<PersonalRecord> = env.storage().instance().get(&repo::PRS).unwrap_or(Vec::new(&env));
        let mut found = false;

        for i in 0..prs.len() {
            if let Some(mut pr) = prs.get(i) {
                if pr.exercise == exercise {
                    if weight > pr.max_weight {
                        pr.max_weight = weight;
                        prs.set(i, pr);
                    }
                    found = true;
                    break;
                }
            }
        }

        if !found {
            prs.push_back(PersonalRecord { exercise, max_weight: weight });
        }

        env.storage().instance().set(&repo::PRS, &prs);
    }

    /**
     * Retrieve the chronological history of logged workouts.
     */
    pub fn get_history(env: Env) -> Vec<Workout> {
        env.storage().instance().get(&repo::LOG).unwrap_or(Vec::new(&env))
    }

    /**
     * Fetch all Personal Records tracked by the contract.
     */
    pub fn get_records(env: Env) -> Vec<PersonalRecord> {
        env.storage().instance().get(&repo::PRS).unwrap_or(Vec::new(&env))
    }
}