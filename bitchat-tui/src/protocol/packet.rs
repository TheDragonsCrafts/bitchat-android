use super::types::MessageType;
use super::compression;
use super::padding;
use anyhow::{anyhow, Result};
use byteorder::{BigEndian, ReadBytesExt, WriteBytesExt};
use std::io::{Cursor, Read, Write};
use std::convert::TryFrom;

pub const SENDER_ID_SIZE: usize = 8;
pub const RECIPIENT_ID_SIZE: usize = 8;
pub const SIGNATURE_SIZE: usize = 64;

// Flags
const FLAG_HAS_RECIPIENT: u8 = 0x01;
const FLAG_HAS_SIGNATURE: u8 = 0x02;
const FLAG_IS_COMPRESSED: u8 = 0x04;
const FLAG_HAS_ROUTE: u8 = 0x08;

#[derive(Debug, Clone, PartialEq)]
pub struct BitchatPacket {
    pub version: u8,
    pub type_: MessageType,
    pub sender_id: [u8; SENDER_ID_SIZE],
    pub recipient_id: Option<[u8; RECIPIENT_ID_SIZE]>,
    pub timestamp: u64,
    pub payload: Vec<u8>,
    pub signature: Option<[u8; SIGNATURE_SIZE]>,
    pub ttl: u8,
    pub route: Option<Vec<[u8; SENDER_ID_SIZE]>>,
}

impl BitchatPacket {
    pub fn new(
        type_: MessageType,
        ttl: u8,
        sender_id: [u8; SENDER_ID_SIZE],
        payload: Vec<u8>,
    ) -> Self {
        Self {
            version: 1,
            type_,
            sender_id,
            recipient_id: None,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as u64,
            payload,
            signature: None,
            ttl,
            route: None,
        }
    }

    pub fn encode(&self) -> Result<Vec<u8>> {
        let (payload_to_write, original_size, is_compressed) = if compression::should_compress(&self.payload) {
            match compression::compress(&self.payload) {
                Some(compressed) => (compressed, Some(self.payload.len()), true),
                None => (self.payload.clone(), None, false),
            }
        } else {
            (self.payload.clone(), None, false)
        };

        let mut buf = Vec::new();

        buf.write_u8(self.version)?;
        buf.write_u8(self.type_.into())?;
        buf.write_u8(self.ttl)?;
        buf.write_u64::<BigEndian>(self.timestamp)?;

        let mut flags = 0u8;
        if self.recipient_id.is_some() {
            flags |= FLAG_HAS_RECIPIENT;
        }
        if self.signature.is_some() {
            flags |= FLAG_HAS_SIGNATURE;
        }
        if is_compressed {
            flags |= FLAG_IS_COMPRESSED;
        }
        if self.version >= 2 && self.route.is_some() {
            flags |= FLAG_HAS_ROUTE;
        }
        buf.write_u8(flags)?;

        let size_field_len = if is_compressed {
            if self.version >= 2 { 4 } else { 2 }
        } else { 0 };

        let payload_data_size = payload_to_write.len() + size_field_len;

        if self.version >= 2 {
            buf.write_u32::<BigEndian>(payload_data_size as u32)?;
        } else {
            buf.write_u16::<BigEndian>(payload_data_size as u16)?;
        }

        buf.write_all(&self.sender_id)?;

        if let Some(rid) = self.recipient_id {
            buf.write_all(&rid)?;
        }

        if self.version >= 2 {
            if let Some(ref route) = self.route {
                let count = route.len().min(255) as u8;
                buf.write_u8(count)?;
                for hop in route.iter().take(count as usize) {
                    buf.write_all(hop)?;
                }
            }
        }

        if is_compressed {
            if let Some(orig_len) = original_size {
                 if self.version >= 2 {
                    buf.write_u32::<BigEndian>(orig_len as u32)?;
                } else {
                    buf.write_u16::<BigEndian>(orig_len as u16)?;
                }
            }
        }
        buf.write_all(&payload_to_write)?;

        if let Some(sig) = self.signature {
            buf.write_all(&sig)?;
        }

        let optimal_size = padding::optimal_block_size(buf.len());
        Ok(padding::pad(&buf, optimal_size))
    }

    pub fn decode(data: &[u8]) -> Result<Self> {
        match Self::decode_core(data) {
            Ok(packet) => Ok(packet),
            Err(_) => {
                let unpadded = padding::unpad(data);
                if unpadded.len() != data.len() {
                    Self::decode_core(&unpadded)
                } else {
                    Err(anyhow!("Failed to decode packet"))
                }
            }
        }
    }

    fn decode_core(data: &[u8]) -> Result<Self> {
        let mut rdr = Cursor::new(data);

        if data.len() < 13 + SENDER_ID_SIZE {
            return Err(anyhow!("Packet too short"));
        }

        let version = rdr.read_u8()?;
        if version != 1 && version != 2 {
            return Err(anyhow!("Unsupported version: {}", version));
        }

        let type_val = rdr.read_u8()?;
        let type_ = MessageType::try_from(type_val)?;
        let ttl = rdr.read_u8()?;
        let timestamp = rdr.read_u64::<BigEndian>()?;
        let flags = rdr.read_u8()?;

        let has_recipient = (flags & FLAG_HAS_RECIPIENT) != 0;
        let has_signature = (flags & FLAG_HAS_SIGNATURE) != 0;
        let is_compressed = (flags & FLAG_IS_COMPRESSED) != 0;
        let has_route = (version >= 2) && ((flags & FLAG_HAS_ROUTE) != 0);

        let payload_len = if version >= 2 {
            rdr.read_u32::<BigEndian>()? as usize
        } else {
            rdr.read_u16::<BigEndian>()? as usize
        };

        let mut sender_id = [0u8; SENDER_ID_SIZE];
        rdr.read_exact(&mut sender_id)?;

        let recipient_id = if has_recipient {
            let mut rid = [0u8; RECIPIENT_ID_SIZE];
            rdr.read_exact(&mut rid)?;
            Some(rid)
        } else {
            None
        };

        let route = if has_route {
            let count = rdr.read_u8()? as usize;
            if count > 0 {
                let mut hops = Vec::with_capacity(count);
                for _ in 0..count {
                    let mut hop = [0u8; SENDER_ID_SIZE];
                    rdr.read_exact(&mut hop)?;
                    hops.push(hop);
                }
                Some(hops)
            } else {
                None
            }
        } else {
            None
        };

        let payload = if is_compressed {
             let len_field_size = if version >= 2 { 4 } else { 2 };
             if payload_len < len_field_size {
                 return Err(anyhow!("Invalid compressed payload length"));
             }

             let original_size = if version >= 2 {
                 rdr.read_u32::<BigEndian>()? as usize
             } else {
                 rdr.read_u16::<BigEndian>()? as usize
             };

             let compressed_size = payload_len - len_field_size;
             let mut compressed_data = vec![0u8; compressed_size];
             rdr.read_exact(&mut compressed_data)?;

             match compression::decompress(&compressed_data, original_size) {
                 Some(d) => d,
                 None => return Err(anyhow!("Decompression failed")),
             }
        } else {
            let mut p = vec![0u8; payload_len];
            rdr.read_exact(&mut p)?;
            p
        };

        let signature = if has_signature {
            let mut s = [0u8; SIGNATURE_SIZE];
            rdr.read_exact(&mut s)?;
            Some(s)
        } else {
            None
        };

        Ok(BitchatPacket {
            version,
            type_,
            sender_id,
            recipient_id,
            timestamp,
            payload,
            signature,
            ttl,
            route,
        })
    }
}
