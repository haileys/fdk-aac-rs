#![doc = include_str!("../README.md")]

pub mod dec;
pub mod enc;

pub use dec::{
    AudioChannelType, Decoder, DecoderError, FileFormat, SbrSignaling, StreamInfo,
    Transport as DecTransport,
};
pub use enc::{
    AudioObjectType, BitRate, ChannelMode as EncChannelMode, Encoder, EncoderError, EncoderParams,
    InfoStruct, Metadata, Transport as EncTransport,
};
pub use fdk_aac_sys as sys;
