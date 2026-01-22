#[cfg(test)]
mod tests {
    use super::super::*;
    use super::super::types::MessageType;

    #[test]
    fn test_packet_encode_decode() {
        let sender = [0x01; 8];
        let payload = b"Hello, world!".to_vec();

        let packet = BitchatPacket::new(
            MessageType::Message,
            7,
            sender,
            payload.clone(),
        );

        let encoded = packet.encode().expect("Failed to encode");
        let decoded = BitchatPacket::decode(&encoded).expect("Failed to decode");

        assert_eq!(packet.version, decoded.version);
        assert_eq!(packet.type_, decoded.type_);
        assert_eq!(packet.sender_id, decoded.sender_id);
        assert_eq!(packet.timestamp, decoded.timestamp);
        assert_eq!(packet.payload, decoded.payload);
        assert_eq!(packet.ttl, decoded.ttl);
        assert!(decoded.recipient_id.is_none());
        assert!(decoded.signature.is_none());
    }

    #[test]
    fn test_packet_compression() {
        let sender = [0x02; 8];
        let payload = "A".repeat(500).into_bytes();

        let packet = BitchatPacket::new(
            MessageType::Message,
            7,
            sender,
            payload.clone(),
        );

        let encoded = packet.encode().expect("Failed to encode");

        let decoded = BitchatPacket::decode(&encoded).expect("Failed to decode");
        assert_eq!(decoded.payload, payload);
    }

    #[test]
    fn test_packet_padding() {
        let sender = [0x03; 8];
        let payload = vec![0u8; 10];

        let packet = BitchatPacket::new(
            MessageType::Message,
            7,
            sender,
            payload,
        );

        let encoded = packet.encode().expect("Failed to encode");

        assert_eq!(encoded.len(), 256);

        let decoded = BitchatPacket::decode(&encoded).expect("Failed to decode");
        assert_eq!(decoded.payload.len(), 10);
    }
}
