#![doc = include_str!("../README.md")]

pub mod enc;
pub mod dec;

pub use enc::{Encoder, EncoderParams, EncoderError, InfoStruct, ChannelMode as EncChannelMode, Transport as EncTransport, AudioObjectType, BitRate};
pub use dec::{Decoder, DecoderError, StreamInfo, Transport as DecTransport};
