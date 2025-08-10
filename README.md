# IC Random Number Generator

A simple, secure random number generator for Internet Computer canisters. Works both on IC and in local development.

Generates random ICRC-1 Subaccounts and UUID v7 style bytes.

## Quick Setup

Add to your `Cargo.toml`:

```toml
[dependencies]
rand = "0.8.5"
getrandom = { version = "0.2.15", features = ["custom"] }
```

Add the rng.rs file to your project in the same directory as your lib.rs file. Now in lib.rs do:

``` rust
pub mod rng;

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
```

see example in lib.rs file.

## Usage

```rust
use ic_cdk::{update};
use crate::rng::{init_rng, generate_uuid_v7, generate_random_subaccount_bytes};


// Generate UUIDs
#[update]
fn create_session_id() -> String {
    generate_uuid_v7()
    // Returns: "018a2f2a-1234-7abc-8def-123456789abc"
}

// Generate random subaccounts for ICRC-1
#[update]
fn create_subaccount() -> [u8; 32] {
    generate_random_subaccount_bytes()
}
```

## Functions

- `init_rng()` - Initialize the RNG (call in `#[init]` and `#[post_upgrade]`)
- `generate_uuid_v7()` - Generate timestamp-ordered UUID v7
- `generate_random_subaccount_bytes()` - Generate 32-byte ICRC-1 subaccount
- `generate_random_bytes(length)` - Generate random bytes of any length

## How It Works

**On Internet Computer:** Uses IC's random beacon via `raw_rand()` for entropy  
**Local Development:** Uses OS entropy source automatically

The library uses a custom `getrandom` implementation to ensure all randomness comes from the same secure source.

## License

MIT
