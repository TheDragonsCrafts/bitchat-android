use serde::{Serialize, Deserialize};
use std::fs;
use std::path::PathBuf;
use anyhow::Result;
use ed25519_dalek::{SigningKey, VerifyingKey};
use rand::rngs::OsRng;

#[derive(Serialize, Deserialize)]
pub struct IdentityStore {
    pub static_private_key: Vec<u8>,
    pub static_public_key: Vec<u8>,
    pub signing_private_key: Vec<u8>,
    pub signing_public_key: Vec<u8>,
}

impl IdentityStore {
    pub fn load_or_create(path: PathBuf) -> Result<Self> {
        if path.exists() {
            let data = fs::read(&path)?;
            let store: IdentityStore = serde_json::from_slice(&data)?;
            Ok(store)
        } else {
            let store = Self::generate()?;
            let data = serde_json::to_vec_pretty(&store)?;
            fs::write(path, data)?;
            Ok(store)
        }
    }

    fn generate() -> Result<Self> {
        // Generate Noise keys (X25519)
        let builder = snow::Builder::new(crate::crypto::get_params()?);
        let keypair = builder.generate_keypair()?;

        // Generate Signing keys (Ed25519)
        let mut csprng = OsRng;
        let signing_key = SigningKey::generate(&mut csprng);
        let verifying_key = VerifyingKey::from(&signing_key);

        Ok(Self {
            static_private_key: keypair.private,
            static_public_key: keypair.public,
            signing_private_key: signing_key.to_bytes().to_vec(),
            signing_public_key: verifying_key.to_bytes().to_vec(),
        })
    }
}
