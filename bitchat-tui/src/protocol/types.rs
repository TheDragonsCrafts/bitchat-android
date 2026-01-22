use std::convert::TryFrom;
use anyhow::{anyhow, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageType {
    Announce = 0x01,
    Message = 0x02,
    Leave = 0x03,
    NoiseHandshake = 0x10,
    NoiseEncrypted = 0x11,
    Fragment = 0x20,
    RequestSync = 0x21,
    FileTransfer = 0x22,
}

impl TryFrom<u8> for MessageType {
    type Error = anyhow::Error;

    fn try_from(value: u8) -> Result<Self> {
        match value {
            0x01 => Ok(MessageType::Announce),
            0x02 => Ok(MessageType::Message),
            0x03 => Ok(MessageType::Leave),
            0x10 => Ok(MessageType::NoiseHandshake),
            0x11 => Ok(MessageType::NoiseEncrypted),
            0x20 => Ok(MessageType::Fragment),
            0x21 => Ok(MessageType::RequestSync),
            0x22 => Ok(MessageType::FileTransfer),
            _ => Err(anyhow!("Unknown MessageType: 0x{:02x}", value)),
        }
    }
}

impl From<MessageType> for u8 {
    fn from(val: MessageType) -> Self {
        val as u8
    }
}
