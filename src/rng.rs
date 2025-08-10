use rand::rngs::StdRng;
use std::cell::RefCell;

// IC-specific imports
#[cfg(target_arch = "wasm32")]
use rand::{RngCore, SeedableRng};

#[cfg(target_arch = "wasm32")]
use std::time::Duration;

// must register custom getrandom implementation
#[cfg(target_arch = "wasm32")]
use getrandom::register_custom_getrandom;

// Local development imports/ host time
#[cfg(not(target_arch = "wasm32"))]
use std::time::{SystemTime, UNIX_EPOCH};

thread_local! {
    // A global random number generator, seeded when the canister is initialized
    static RNG: RefCell<Option<StdRng>> = const { RefCell::new(None) };
}

/// Initialize the random number generator
/// Must be called during canister initialization
/// Note: Randomness on the IC is async, and the custom getrandom function can't be async,
/// so we seed an RNG instead of always calling raw_rand directly.
#[cfg(target_arch = "wasm32")]
pub fn init_rng() {
    // Schedule async call to get entropy from IC's random beacon
    ic_cdk_timers::set_timer(Duration::ZERO, || ic_cdk::spawn(async {
        let (seed,) = ic_cdk::api::management_canister::main::raw_rand().await.unwrap();
        // StdRng is from the `rand` crate. It makes for a good default but any RNG implementation would work
        RNG.with(|rng| *rng.borrow_mut() = Some(StdRng::from_seed(seed.try_into().unwrap())));
    }));
}

/// No-op for local development - OS provides randomness
#[cfg(not(target_arch = "wasm32"))]
pub fn init_rng() {
    // OS provides sufficient randomness in local development
}

/// Register custom getrandom implementation for IC
/// Only on the IC do we override getrandom; on the host we use the normal OS source.
#[cfg(target_arch = "wasm32")]
register_custom_getrandom!(custom_getrandom);

/// Custom getrandom implementation for Internet Computer
#[cfg(target_arch = "wasm32")]
fn custom_getrandom(buf: &mut [u8]) -> Result<(), getrandom::Error> {
    RNG.with(|rng| {
        rng.borrow_mut().as_mut().unwrap().fill_bytes(buf)
    });
    Ok(())
}

/// Get current timestamp in milliseconds
fn current_time_millis() -> u64 {
    #[cfg(target_arch = "wasm32")]
    {
        ic_cdk::api::time() / 1_000_000 // Convert nanoseconds to milliseconds
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock went backwards")
            .as_millis() as u64
    }
}

/// Generate a UUID v7 with timestamp and random components
/// Returns format: xxxxxxxx-xxxx-7xxx-xxxx-xxxxxxxxxxxx
pub fn generate_uuid_v7() -> String {
    let mut random_bytes = [0u8; 10];
    getrandom::getrandom(&mut random_bytes).expect("Failed to get random bytes");

    let timestamp = current_time_millis();

    // UUID v7 format with proper timestamp encoding
    let time_high = (timestamp >> 16) as u32;
    let time_mid = (timestamp & 0xFFFF) as u16;
    let time_hi_and_version = 0x7000 | ((timestamp >> 48) & 0x0FFF) as u16;
    
    // Set variant bits (10xxxxxx for RFC 4122)
    let clock_seq_hi_and_reserved = 0x80 | (random_bytes[0] & 0x3F);
    let clock_seq_low = random_bytes[1];
    
    // Last 6 bytes are pure random
    let node = u64::from_be_bytes([
        0, 0, // pad to 8 bytes
        random_bytes[2], random_bytes[3], random_bytes[4], 
        random_bytes[5], random_bytes[6], random_bytes[7]
    ]) & 0xFFFFFFFFFFFF; // Keep only 48 bits

    format!(
        "{time_high:08x}-{time_mid:04x}-{time_hi_and_version:04x}-{clock_seq_hi_and_reserved:02x}{clock_seq_low:02x}-{node:012x}"
    )
}

/// Alternative implementation
pub fn generate_uuid_v7_2() -> String {
    let mut random_bytes = [0u8; 10];
    getrandom::getrandom(&mut random_bytes).expect("Failed to get random bytes");

    let timestamp = current_time_millis();

    format!(
        "{:08x}-{:04x}-7{:03x}-{:04x}-{:010x}",
        (timestamp >> 32) as u32,
        (timestamp >> 16) as u16,
        timestamp as u16,
        u16::from_be_bytes([random_bytes[0], random_bytes[1]]),
        u64::from_be_bytes([random_bytes[2], random_bytes[3], random_bytes[4], random_bytes[5], random_bytes[6], random_bytes[7], random_bytes[8], random_bytes[9]]) & 0x3FFFFFFFFFFFFFFF | 0x8000000000000000
    )
}

/// Generate a 32-byte array for ICRC-1 subaccounts
pub fn generate_random_subaccount_bytes() -> [u8; 32] {
    let mut bytes = [0u8; 32];
    // Use the custom getrandom implementation
    getrandom::getrandom(&mut bytes).expect("Failed to get random bytes");
    bytes
}

/// Generate random bytes of any length
pub fn generate_random_bytes(length: usize) -> Vec<u8> {
    let mut bytes = vec![0u8; length];
    // Use the custom getrandom implementation
    getrandom::getrandom(&mut bytes).expect("Failed to get random bytes");
    bytes
}
