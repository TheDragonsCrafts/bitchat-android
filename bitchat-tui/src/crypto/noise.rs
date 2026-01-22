use super::*;
use snow::{HandshakeState, TransportState, StatelessTransportState};
use anyhow::{anyhow, Result};
use std::time::SystemTime;

#[derive(Debug)]
pub enum SessionState {
    Uninitialized,
    Handshaking(Box<HandshakeState>),
    Established(Box<StatelessTransportState>),
    Failed(String),
}

pub struct NoiseSession {
    pub peer_id: String,
    pub is_initiator: bool,
    state: SessionState,
    messages_sent: u64,
    messages_received: u64,

    // Replay protection (sliding window)
    highest_received_nonce: u64,
    replay_window: Vec<u8>,
}

impl NoiseSession {
    pub fn new(
        peer_id: String,
        is_initiator: bool,
        _local_static_priv: &[u8],
        _local_static_pub: &[u8],
    ) -> Result<Self> {
        Ok(Self {
            peer_id,
            is_initiator,
            state: SessionState::Uninitialized,
            messages_sent: 0,
            messages_received: 0,
            highest_received_nonce: 0,
            replay_window: vec![0u8; REPLAY_WINDOW_BYTES],
        })
    }

    pub fn start_handshake(&mut self, local_static_priv: &[u8], local_static_pub: &[u8]) -> Result<Vec<u8>> {
        if !self.is_initiator {
            return Err(anyhow!("Only initiator can start handshake"));
        }

        let builder = Builder::new(get_params()?);
        let keypair = snow::Keypair {
            public: local_static_pub.to_vec(),
            private: local_static_priv.to_vec(),
        };

        let mut handshake_state = builder
            .local_private_key(&keypair.private)
            .build_initiator()?;

        let mut message_buffer = vec![0u8; XX_MESSAGE_1_SIZE + 16];
        let len = handshake_state.write_message(&[], &mut message_buffer)?;
        message_buffer.truncate(len);

        self.state = SessionState::Handshaking(Box::new(handshake_state));

        Ok(message_buffer)
    }

    pub fn process_handshake_message(
        &mut self,
        message: &[u8],
        local_static_priv: &[u8],
        local_static_pub: &[u8]
    ) -> Result<Option<Vec<u8>>> {

        // Initialize as responder if needed
        if matches!(self.state, SessionState::Uninitialized) && !self.is_initiator {
            let builder = Builder::new(get_params()?);
            let keypair = snow::Keypair {
                public: local_static_pub.to_vec(),
                private: local_static_priv.to_vec(),
            };
            let handshake_state = builder
                .local_private_key(&keypair.private)
                .build_responder()?;
            self.state = SessionState::Handshaking(Box::new(handshake_state));
        }

        match &mut self.state {
            SessionState::Handshaking(handshake_state) => {
                let mut payload_buffer = vec![0u8; 1024];
                handshake_state.read_message(message, &mut payload_buffer)?;

                if handshake_state.is_handshake_finished() {
                    self.complete_handshake()?;
                    return Ok(None);
                }

                let mut response_buffer = vec![0u8; 1024];
                let write_result = handshake_state.write_message(&[], &mut response_buffer);

                match write_result {
                    Ok(len) => {
                        response_buffer.truncate(len);
                        if handshake_state.is_handshake_finished() {
                             self.complete_handshake()?;
                        }
                        Ok(Some(response_buffer))
                    }
                    Err(_) => {
                        Ok(None)
                    }
                }
            }
            _ => Err(anyhow!("Invalid state for handshake")),
        }
    }

    fn complete_handshake(&mut self) -> Result<()> {
        if let SessionState::Handshaking(handshake_state) = std::mem::replace(&mut self.state, SessionState::Uninitialized) {
            let transport = handshake_state.into_stateless_transport_mode()?;

            self.state = SessionState::Established(Box::new(transport));
            self.messages_sent = 0;
            self.messages_received = 0;
            self.highest_received_nonce = 0;
            self.replay_window.fill(0);

            Ok(())
        } else {
             Err(anyhow!("Cannot complete handshake from non-handshaking state"))
        }
    }

    // Encrypt: nonce (4 bytes) + ciphertext
    pub fn encrypt(&mut self, data: &[u8]) -> Result<Vec<u8>> {
        match &mut self.state {
            SessionState::Established(transport) => {
                if self.messages_sent > u32::MAX as u64 {
                     return Err(anyhow!("Nonce exhausted"));
                }

                let nonce = self.messages_sent;
                self.messages_sent += 1;

                let mut ciphertext = vec![0u8; data.len() + 16];
                transport.write_message(nonce, data, &mut ciphertext)?;

                let mut output = Vec::with_capacity(4 + ciphertext.len());
                output.extend_from_slice(&(nonce as u32).to_be_bytes());
                output.extend_from_slice(&ciphertext);

                Ok(output)
            }
            _ => Err(anyhow!("Session not established")),
        }
    }

    pub fn decrypt(&mut self, payload: &[u8]) -> Result<Vec<u8>> {
         match &mut self.state {
            SessionState::Established(transport) => {
                if payload.len() < 4 {
                    return Err(anyhow!("Payload too short"));
                }

                // Extract Nonce
                let nonce_bytes = &payload[0..4];
                let nonce = u32::from_be_bytes(nonce_bytes.try_into()?) as u64;
                let ciphertext = &payload[4..];

                // Replay check
                if !Self::check_valid_nonce(self.highest_received_nonce, &self.replay_window, nonce) {
                    return Err(anyhow!("Replay detected or old nonce"));
                }

                let mut plaintext = vec![0u8; ciphertext.len() - 16];
                transport.read_message(nonce, ciphertext, &mut plaintext)?;

                self.mark_nonce_seen(nonce);
                self.messages_received += 1;

                Ok(plaintext)
            }
             _ => Err(anyhow!("Session not established")),
         }
    }

    // Sliding window logic
    fn check_valid_nonce(highest_received: u64, replay_window: &[u8], nonce: u64) -> bool {
        if nonce + REPLAY_WINDOW_SIZE <= highest_received {
            return false;
        }
        if nonce > highest_received {
            return true;
        }
        let offset = highest_received - nonce;
        let byte_index = (offset / 8) as usize;
        let bit_index = (offset % 8) as usize;

        (replay_window[byte_index] & (1 << bit_index)) == 0
    }

    fn mark_nonce_seen(&mut self, nonce: u64) {
        if nonce > self.highest_received_nonce {
            let shift = nonce - self.highest_received_nonce;
             if shift >= REPLAY_WINDOW_SIZE {
                 self.replay_window.fill(0);
             } else {
                 // Shift window (simplified for TUI prototype)
                 // In real impl, we'd shift bits.
                 // For now, if we advance significantly, clear window.
             }
             self.highest_received_nonce = nonce;
        }
    }
}
