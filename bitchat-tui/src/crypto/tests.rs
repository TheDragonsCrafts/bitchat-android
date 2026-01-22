#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::{NoiseSession, get_params, XX_MESSAGE_1_SIZE, XX_MESSAGE_2_SIZE, XX_MESSAGE_3_SIZE};

    #[test]
    fn test_noise_handshake_and_transport() {
        let static_p1_priv = [1u8; 32];
        let static_p1_pub = [1u8; 32];

        let builder = snow::Builder::new(get_params().unwrap());
        let keypair1 = builder.generate_keypair().unwrap();
        let keypair2 = builder.generate_keypair().unwrap();

        let mut initiator = NoiseSession::new(
            "peer2".to_string(),
            true,
            &keypair1.private,
            &keypair1.public,
        ).unwrap();

        let mut responder = NoiseSession::new(
            "peer1".to_string(),
            false,
            &keypair2.private,
            &keypair2.public,
        ).unwrap();

        // 1. Initiator starts -> msg1
        let msg1 = initiator.start_handshake(&keypair1.private, &keypair1.public).unwrap();
        assert_eq!(msg1.len(), XX_MESSAGE_1_SIZE);

        // 2. Responder processes msg1 -> msg2
        let msg2_opt = responder.process_handshake_message(&msg1, &keypair2.private, &keypair2.public).unwrap();
        assert!(msg2_opt.is_some());
        let msg2 = msg2_opt.unwrap();
        assert_eq!(msg2.len(), XX_MESSAGE_2_SIZE);

        // 3. Initiator processes msg2 -> msg3
        let msg3_opt = initiator.process_handshake_message(&msg2, &keypair1.private, &keypair1.public).unwrap();
        assert!(msg3_opt.is_some());
        let msg3 = msg3_opt.unwrap();
        assert_eq!(msg3.len(), XX_MESSAGE_3_SIZE);

        // 4. Responder processes msg3 -> Done
        let msg4_opt = responder.process_handshake_message(&msg3, &keypair2.private, &keypair2.public).unwrap();
        assert!(msg4_opt.is_none());

        // Test Transport
        let plaintext = b"Hello Secure World";
        let encrypted = initiator.encrypt(plaintext).unwrap();

        // format: [nonce 4B][ciphertext]
        assert_eq!(encrypted.len(), 4 + plaintext.len() + 16);

        let decrypted = responder.decrypt(&encrypted).unwrap();
        assert_eq!(decrypted, plaintext);

        // Test back
        let response = b"Hello Initiator";
        let encrypted_resp = responder.encrypt(response).unwrap();
        let decrypted_resp = initiator.decrypt(&encrypted_resp).unwrap();
        assert_eq!(decrypted_resp, response);
    }
}
