//! IC Random Number Generator
//! 
//! A simple random number generator for Internet Computer canisters that provides:
//! - Cross-platform compatibility (IC and local development)
//! - UUID v7 generation with timestamp and random components  
//! - Secure random byte generation for subaccounts and other purposes

use ic_cdk::{init, post_upgrade};
// make sure to do this in lib.rs:
pub mod rng;

// Re-export the main functions
pub use rng::{init_rng, generate_uuid_v7, generate_random_subaccount_bytes, generate_random_bytes};
// or, if you use the rng in another file, simply do:
use crate::rng::{init_rng, generate_uuid_v7, generate_random_subaccount_bytes, generate_random_bytes};


// ~~~~~~~~~~~~~~~~~~~~~~ Initialization in lib.rs ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

//initialize rng on canister start
#[init]
fn init() {
    rng::init_rng();
}

// Post-upgrade initialization
#[post_upgrade]
fn post_upgrade() {
    rng::init_rng();
}

// ~~~~~~~~~~~~~~~~~~~~~~ example usage ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
// Example 1: Generate a unique organization ID.
    let org_id = generate_uuid_v7();

// Example 2: Generating ICRC-1 subaccount
    use icrc_ledger_types::icrc1::account::Account;
    
    // Generate a random 32-byte subaccount.
    let subaccount_bytes = generate_random_subaccount_bytes();
    
    // Create a new Account using the current canister's ID as owner.
    let new_account = Account {
        owner: ic_cdk::api::id(),
        subaccount: Some(subaccount_bytes),
    };