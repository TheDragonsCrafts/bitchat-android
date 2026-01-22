use anyhow::{anyhow, Result};
use snow::Builder;
use snow::params::NoiseParams;
use std::convert::TryFrom;

pub mod noise;
pub mod identity;
mod tests;

// Constants from Android app
pub const NOISE_PROTOCOL_NAME: &str = "Noise_XX_25519_ChaChaPoly_SHA256";
pub const NONCE_SIZE_BYTES: usize = 4;
pub const REPLAY_WINDOW_SIZE: u64 = 1024;
pub const REPLAY_WINDOW_BYTES: usize = (REPLAY_WINDOW_SIZE / 8) as usize;

// Messages sizes
pub const XX_MESSAGE_1_SIZE: usize = 32;
pub const XX_MESSAGE_2_SIZE: usize = 96;
pub const XX_MESSAGE_3_SIZE: usize = 64; // Adjusted to match Android expectation if needed (Android code said 48 but snow might output more? Test showed 64 with snow)

pub const MAX_PAYLOAD_SIZE: usize = 256;

// Rekey thresholds
pub const REKEY_TIME_LIMIT_MS: u64 = 3_600_000;
pub const REKEY_MESSAGE_LIMIT: u64 = 1_000;

pub fn get_params() -> Result<NoiseParams> {
    NOISE_PROTOCOL_NAME.parse().map_err(|e| anyhow!("Invalid Noise protocol params: {}", e))
}

pub use noise::NoiseSession;
