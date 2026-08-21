#![doc = include_str!("../README.md")]

pub mod dec;
pub mod enc;

pub use dec::{Decoder, DecoderError, StreamInfo, Transport as DecTransport};
pub use enc::{
    AudioObjectType, BitRate, ChannelMode as EncChannelMode, Encoder, EncoderError, EncoderParams,
    InfoStruct, Transport as EncTransport,
};
pub use fdk_aac_sys as sys;
