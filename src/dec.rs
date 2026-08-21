use std::fmt::{self, Debug, Display};
use std::mem::MaybeUninit;
use std::os::raw::{c_int, c_uint};

use fdk_aac_sys as sys;

pub use sys::CStreamInfo as StreamInfo;
pub use sys::LIB_INFO as LibInfo;

// Flags mirroring aacdecoder_lib.h
pub const DEC_CONCEAL: u32 = sys::AACDEC_CONCEAL;
pub const DEC_FLUSH: u32 = sys::AACDEC_FLUSH;
pub const DEC_INTR: u32 = sys::AACDEC_INTR;
pub const DEC_CLRHIST: u32 = sys::AACDEC_CLRHIST;

// ---------------------------------------------------------------------------
// Error
// ---------------------------------------------------------------------------
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct DecoderError(pub sys::AAC_DECODER_ERROR);

impl DecoderError {
    pub const OUT_OF_MEMORY: DecoderError =
        DecoderError(sys::AAC_DECODER_ERROR_AAC_DEC_OUT_OF_MEMORY);
    pub const UNKNOWN: DecoderError = DecoderError(sys::AAC_DECODER_ERROR_AAC_DEC_UNKNOWN);
    pub const TRANSPORT_SYNC_ERROR: DecoderError =
        DecoderError(sys::AAC_DECODER_ERROR_AAC_DEC_TRANSPORT_SYNC_ERROR);
    pub const NOT_ENOUGH_BITS: DecoderError =
        DecoderError(sys::AAC_DECODER_ERROR_AAC_DEC_NOT_ENOUGH_BITS);
    pub const INVALID_HANDLE: DecoderError =
        DecoderError(sys::AAC_DECODER_ERROR_AAC_DEC_INVALID_HANDLE);
    pub const UNSUPPORTED_AOT: DecoderError =
        DecoderError(sys::AAC_DECODER_ERROR_AAC_DEC_UNSUPPORTED_AOT);
    pub const UNSUPPORTED_FORMAT: DecoderError =
        DecoderError(sys::AAC_DECODER_ERROR_AAC_DEC_UNSUPPORTED_FORMAT);
    pub const UNSUPPORTED_ER_FORMAT: DecoderError =
        DecoderError(sys::AAC_DECODER_ERROR_AAC_DEC_UNSUPPORTED_ER_FORMAT);
    pub const UNSUPPORTED_EPCONFIG: DecoderError =
        DecoderError(sys::AAC_DECODER_ERROR_AAC_DEC_UNSUPPORTED_EPCONFIG);
    pub const UNSUPPORTED_MULTILAYER: DecoderError =
        DecoderError(sys::AAC_DECODER_ERROR_AAC_DEC_UNSUPPORTED_MULTILAYER);
    pub const UNSUPPORTED_CHANNELCONFIG: DecoderError =
        DecoderError(sys::AAC_DECODER_ERROR_AAC_DEC_UNSUPPORTED_CHANNELCONFIG);
    pub const UNSUPPORTED_SAMPLINGRATE: DecoderError =
        DecoderError(sys::AAC_DECODER_ERROR_AAC_DEC_UNSUPPORTED_SAMPLINGRATE);
    pub const INVALID_SBR_CONFIG: DecoderError =
        DecoderError(sys::AAC_DECODER_ERROR_AAC_DEC_INVALID_SBR_CONFIG);
    pub const SET_PARAM_FAIL: DecoderError =
        DecoderError(sys::AAC_DECODER_ERROR_AAC_DEC_SET_PARAM_FAIL);
    pub const NEED_TO_RESTART: DecoderError =
        DecoderError(sys::AAC_DECODER_ERROR_AAC_DEC_NEED_TO_RESTART);
    pub const OUTPUT_BUFFER_TOO_SMALL: DecoderError =
        DecoderError(sys::AAC_DECODER_ERROR_AAC_DEC_OUTPUT_BUFFER_TOO_SMALL);
    pub const TRANSPORT_ERROR: DecoderError =
        DecoderError(sys::AAC_DECODER_ERROR_AAC_DEC_TRANSPORT_ERROR);
    pub const PARSE_ERROR: DecoderError = DecoderError(sys::AAC_DECODER_ERROR_AAC_DEC_PARSE_ERROR);
    pub const UNSUPPORTED_EXTENSION_PAYLOAD: DecoderError =
        DecoderError(sys::AAC_DECODER_ERROR_AAC_DEC_UNSUPPORTED_EXTENSION_PAYLOAD);
    pub const DECODE_FRAME_ERROR: DecoderError =
        DecoderError(sys::AAC_DECODER_ERROR_AAC_DEC_DECODE_FRAME_ERROR);
    pub const CRC_ERROR: DecoderError = DecoderError(sys::AAC_DECODER_ERROR_AAC_DEC_CRC_ERROR);
    pub const INVALID_CODE_BOOK: DecoderError =
        DecoderError(sys::AAC_DECODER_ERROR_AAC_DEC_INVALID_CODE_BOOK);
    pub const UNSUPPORTED_PREDICTION: DecoderError =
        DecoderError(sys::AAC_DECODER_ERROR_AAC_DEC_UNSUPPORTED_PREDICTION);
    pub const UNSUPPORTED_CCE: DecoderError =
        DecoderError(sys::AAC_DECODER_ERROR_AAC_DEC_UNSUPPORTED_CCE);
    pub const UNSUPPORTED_LFE: DecoderError =
        DecoderError(sys::AAC_DECODER_ERROR_AAC_DEC_UNSUPPORTED_LFE);
    pub const UNSUPPORTED_GAIN_CONTROL_DATA: DecoderError =
        DecoderError(sys::AAC_DECODER_ERROR_AAC_DEC_UNSUPPORTED_GAIN_CONTROL_DATA);
    pub const UNSUPPORTED_SBA: DecoderError =
        DecoderError(sys::AAC_DECODER_ERROR_AAC_DEC_UNSUPPORTED_SBA);
    pub const TNS_READ_ERROR: DecoderError =
        DecoderError(sys::AAC_DECODER_ERROR_AAC_DEC_TNS_READ_ERROR);
    pub const RVLC_ERROR: DecoderError = DecoderError(sys::AAC_DECODER_ERROR_AAC_DEC_RVLC_ERROR);
    pub const ANC_DATA_ERROR: DecoderError =
        DecoderError(sys::AAC_DECODER_ERROR_AAC_DEC_ANC_DATA_ERROR);
    pub const TOO_SMALL_ANC_BUFFER: DecoderError =
        DecoderError(sys::AAC_DECODER_ERROR_AAC_DEC_TOO_SMALL_ANC_BUFFER);
    pub const TOO_MANY_ANC_ELEMENTS: DecoderError =
        DecoderError(sys::AAC_DECODER_ERROR_AAC_DEC_TOO_MANY_ANC_ELEMENTS);
    pub const OK: DecoderError = DecoderError(sys::AAC_DECODER_ERROR_AAC_DEC_OK);

    pub fn code(self) -> sys::AAC_DECODER_ERROR {
        self.0
    }

    pub fn is_ok(self) -> bool {
        self.0 == sys::AAC_DECODER_ERROR_AAC_DEC_OK
    }

    pub fn is_output_valid(self) -> bool {
        self.0 == sys::AAC_DECODER_ERROR_AAC_DEC_OK || Self::is_decode_error(self.0)
    }
    pub fn is_init_error(self) -> bool {
        Self::is_init_error_raw(self.0)
    }
    pub fn is_decode_error_flag(self) -> bool {
        Self::is_decode_error(self.0)
    }
    pub fn is_sync_error(self) -> bool {
        Self::is_sync_error_raw(self.0)
    }
    pub fn is_anc_error(self) -> bool {
        Self::is_anc_error_raw(self.0)
    }

    fn is_init_error_raw(err: sys::AAC_DECODER_ERROR) -> bool {
        (sys::AAC_DECODER_ERROR_aac_dec_init_error_start
            ..=sys::AAC_DECODER_ERROR_aac_dec_init_error_end)
            .contains(&err)
    }
    fn is_decode_error(err: sys::AAC_DECODER_ERROR) -> bool {
        (sys::AAC_DECODER_ERROR_aac_dec_decode_error_start
            ..=sys::AAC_DECODER_ERROR_aac_dec_decode_error_end)
            .contains(&err)
    }
    fn is_sync_error_raw(err: sys::AAC_DECODER_ERROR) -> bool {
        (sys::AAC_DECODER_ERROR_aac_dec_sync_error_start
            ..=sys::AAC_DECODER_ERROR_aac_dec_sync_error_end)
            .contains(&err)
    }
    fn is_anc_error_raw(err: sys::AAC_DECODER_ERROR) -> bool {
        (sys::AAC_DECODER_ERROR_aac_dec_anc_data_error_start
            ..=sys::AAC_DECODER_ERROR_aac_dec_anc_data_error_end)
            .contains(&err)
    }

    pub fn message(&self) -> &'static str {
        match self.0 {
            sys::AAC_DECODER_ERROR_AAC_DEC_OK => "No error occurred. Output buffer is valid and error free.",
            sys::AAC_DECODER_ERROR_AAC_DEC_OUT_OF_MEMORY => "Heap returned NULL pointer. Output buffer is invalid.",
            sys::AAC_DECODER_ERROR_AAC_DEC_UNKNOWN => "Error condition is of unknown reason, or from a another module. Output buffer is invalid.",
            sys::AAC_DECODER_ERROR_aac_dec_sync_error_start => "Synchronization errors. Output buffer is invalid.",
            sys::AAC_DECODER_ERROR_AAC_DEC_TRANSPORT_SYNC_ERROR => "The transport decoder had synchronization problems. Do not exit decoding. Just feed new bitstream data.",
            sys::AAC_DECODER_ERROR_AAC_DEC_NOT_ENOUGH_BITS => "The input buffer ran out of bits.",
            sys::AAC_DECODER_ERROR_aac_dec_init_error_start => "Initialization errors. Output buffer is invalid.",
            sys::AAC_DECODER_ERROR_AAC_DEC_INVALID_HANDLE => "The handle passed to the function call was invalid (NULL).",
            sys::AAC_DECODER_ERROR_AAC_DEC_UNSUPPORTED_AOT => "The AOT found in the configuration is not supported.",
            sys::AAC_DECODER_ERROR_AAC_DEC_UNSUPPORTED_FORMAT => "The bitstream format is not supported. ",
            sys::AAC_DECODER_ERROR_AAC_DEC_UNSUPPORTED_ER_FORMAT => "The error resilience tool format is not supported.",
            sys::AAC_DECODER_ERROR_AAC_DEC_UNSUPPORTED_EPCONFIG => "The error protection format is not supported.",
            sys::AAC_DECODER_ERROR_AAC_DEC_UNSUPPORTED_MULTILAYER => "More than one layer for AAC scalable is not supported.",
            sys::AAC_DECODER_ERROR_AAC_DEC_UNSUPPORTED_CHANNELCONFIG => "The channel configuration (either number or arrangement) is not supported.",
            sys::AAC_DECODER_ERROR_AAC_DEC_UNSUPPORTED_SAMPLINGRATE => "The sample rate specified in the configuration is not supported.",
            sys::AAC_DECODER_ERROR_AAC_DEC_INVALID_SBR_CONFIG => "The SBR configuration is not supported.",
            sys::AAC_DECODER_ERROR_AAC_DEC_SET_PARAM_FAIL => "The parameter could not be set. Either the value was out of range or the parameter does  not exist.",
            sys::AAC_DECODER_ERROR_AAC_DEC_NEED_TO_RESTART => "The decoder needs to be restarted, since the required configuration change cannot be performed.",
            sys::AAC_DECODER_ERROR_AAC_DEC_OUTPUT_BUFFER_TOO_SMALL => "The provided output buffer is too small.",
            sys::AAC_DECODER_ERROR_aac_dec_decode_error_start => "Decode errors. Output buffer is valid but concealed.",
            sys::AAC_DECODER_ERROR_AAC_DEC_TRANSPORT_ERROR => "The transport decoder encountered an unexpected error.",
            sys::AAC_DECODER_ERROR_AAC_DEC_PARSE_ERROR => "Error while parsing the bitstream. Most probably it is corrupted, or the system crashed.",
            sys::AAC_DECODER_ERROR_AAC_DEC_UNSUPPORTED_EXTENSION_PAYLOAD => "Error while parsing the extension payload of the bitstream. The extension payload type found is not supported.",
            sys::AAC_DECODER_ERROR_AAC_DEC_DECODE_FRAME_ERROR => "The parsed bitstream value is out of range. Most probably the bitstream is corrupt, or the system crashed.",
            sys::AAC_DECODER_ERROR_AAC_DEC_CRC_ERROR => "The embedded CRC did not match.",
            sys::AAC_DECODER_ERROR_AAC_DEC_INVALID_CODE_BOOK => "An invalid codebook was signaled. Most probably the bitstream is corrupt, or the system  crashed.",
            sys::AAC_DECODER_ERROR_AAC_DEC_UNSUPPORTED_PREDICTION => "Predictor found, but not supported in the AAC Low Complexity profile. Most probably the bitstream is corrupt, or has a wrong format.",
            sys::AAC_DECODER_ERROR_AAC_DEC_UNSUPPORTED_CCE => "A CCE element was found which is not supported. Most probably the bitstream is corrupt, or has a wrong format.",
            sys::AAC_DECODER_ERROR_AAC_DEC_UNSUPPORTED_LFE => "A LFE element was found which is not supported. Most probably the bitstream is corrupt, or has a wrong format.",
            sys::AAC_DECODER_ERROR_AAC_DEC_UNSUPPORTED_GAIN_CONTROL_DATA => "Gain control data found but not supported. Most probably the bitstream is corrupt, or has a wrong format.",
            sys::AAC_DECODER_ERROR_AAC_DEC_UNSUPPORTED_SBA => "SBA found, but currently not supported in the BSAC profile.",
            sys::AAC_DECODER_ERROR_AAC_DEC_TNS_READ_ERROR => "Error while reading TNS data. Most probably the bitstream is corrupt or the system crashed.",
            sys::AAC_DECODER_ERROR_AAC_DEC_RVLC_ERROR => "Error while decoding error resilient data.",
            sys::AAC_DECODER_ERROR_aac_dec_anc_data_error_start => "Ancillary data errors. Output buffer is valid.",
            sys::AAC_DECODER_ERROR_AAC_DEC_ANC_DATA_ERROR => "Non severe error concerning the ancillary data handling.",
            sys::AAC_DECODER_ERROR_AAC_DEC_TOO_SMALL_ANC_BUFFER => "The registered ancillary data buffer is too small to receive the parsed data.",
            sys::AAC_DECODER_ERROR_AAC_DEC_TOO_MANY_ANC_ELEMENTS => "More than the allowed number of ancillary data elements should be written to buffer.",
            _ => "Unknown error",
        }
    }
}

impl Debug for DecoderError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "DecoderError {{ code: {:?}, message: {:?} }}",
            self.0 as c_int,
            self.message()
        )
    }
}

impl Display for DecoderError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.message())
    }
}

impl std::error::Error for DecoderError {}

fn check(e: sys::AAC_DECODER_ERROR) -> Result<(), DecoderError> {
    if e == sys::AAC_DECODER_ERROR_AAC_DEC_OK {
        Ok(())
    } else {
        Err(DecoderError(e))
    }
}

// ---------------------------------------------------------------------------
// Transport
// ---------------------------------------------------------------------------
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Transport {
    Raw,
    Adif,
    Adts,
    Latm,
    LatmOutOfBand,
    Loas,
    Drm,
    Unknown(i32),
}

impl Transport {
    pub fn to_sys(self) -> sys::TRANSPORT_TYPE {
        match self {
            Transport::Raw => sys::TRANSPORT_TYPE_TT_MP4_RAW,
            Transport::Adif => sys::TRANSPORT_TYPE_TT_MP4_ADIF,
            Transport::Adts => sys::TRANSPORT_TYPE_TT_MP4_ADTS,
            Transport::Latm => sys::TRANSPORT_TYPE_TT_MP4_LATM_MCP1,
            Transport::LatmOutOfBand => sys::TRANSPORT_TYPE_TT_MP4_LATM_MCP0,
            Transport::Loas => sys::TRANSPORT_TYPE_TT_MP4_LOAS,
            Transport::Drm => sys::TRANSPORT_TYPE_TT_DRM,
            Transport::Unknown(v) => v,
        }
    }
    pub fn from_sys(v: sys::TRANSPORT_TYPE) -> Self {
        match v {
            x if x == sys::TRANSPORT_TYPE_TT_MP4_RAW => Transport::Raw,
            x if x == sys::TRANSPORT_TYPE_TT_MP4_ADIF => Transport::Adif,
            x if x == sys::TRANSPORT_TYPE_TT_MP4_ADTS => Transport::Adts,
            x if x == sys::TRANSPORT_TYPE_TT_MP4_LATM_MCP1 => Transport::Latm,
            x if x == sys::TRANSPORT_TYPE_TT_MP4_LATM_MCP0 => Transport::LatmOutOfBand,
            x if x == sys::TRANSPORT_TYPE_TT_MP4_LOAS => Transport::Loas,
            x if x == sys::TRANSPORT_TYPE_TT_DRM => Transport::Drm,
            other => Transport::Unknown(other),
        }
    }
    /// Mirrors `TT_IS_PACKET(x)` macro in FDK_audio.h – true for packet-based transports (RAW, DRM, LATM).
    pub fn is_packet(self) -> bool {
        matches!(
            self,
            Transport::Raw | Transport::Drm | Transport::Latm | Transport::LatmOutOfBand
        )
    }
    /// Raw check for sys value (also covers Unknown with raw value).
    pub fn is_packet_sys(v: sys::TRANSPORT_TYPE) -> bool {
        v == sys::TRANSPORT_TYPE_TT_MP4_RAW
            || v == sys::TRANSPORT_TYPE_TT_DRM
            || v == sys::TRANSPORT_TYPE_TT_MP4_LATM_MCP0
            || v == sys::TRANSPORT_TYPE_TT_MP4_LATM_MCP1
    }
}

// ---------------------------------------------------------------------------
// FDK audio helpers – special-purpose enums from FDK_audio.h
// ---------------------------------------------------------------------------
/// Safe wrapper for `AUDIO_CHANNEL_TYPE` (speaker description tags, see FDK_audio.h:261).
/// Bit 0-3: horizontal, Bit 4-7: vertical.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum AudioChannelType {
    None = sys::AUDIO_CHANNEL_TYPE_ACT_NONE as u32,
    Front = sys::AUDIO_CHANNEL_TYPE_ACT_FRONT as u32,
    Side = sys::AUDIO_CHANNEL_TYPE_ACT_SIDE as u32,
    Back = sys::AUDIO_CHANNEL_TYPE_ACT_BACK as u32,
    Lfe = sys::AUDIO_CHANNEL_TYPE_ACT_LFE as u32,
    Top = sys::AUDIO_CHANNEL_TYPE_ACT_TOP as u32,
    FrontTop = sys::AUDIO_CHANNEL_TYPE_ACT_FRONT_TOP as u32,
    SideTop = sys::AUDIO_CHANNEL_TYPE_ACT_SIDE_TOP as u32,
    BackTop = sys::AUDIO_CHANNEL_TYPE_ACT_BACK_TOP as u32,
    Bottom = sys::AUDIO_CHANNEL_TYPE_ACT_BOTTOM as u32,
    FrontBottom = sys::AUDIO_CHANNEL_TYPE_ACT_FRONT_BOTTOM as u32,
    SideBottom = sys::AUDIO_CHANNEL_TYPE_ACT_SIDE_BOTTOM as u32,
    BackBottom = sys::AUDIO_CHANNEL_TYPE_ACT_BACK_BOTTOM as u32,
    Unknown(u32),
}

impl AudioChannelType {
    pub fn from_sys(v: sys::AUDIO_CHANNEL_TYPE) -> Self {
        match v {
            sys::AUDIO_CHANNEL_TYPE_ACT_NONE => AudioChannelType::None,
            sys::AUDIO_CHANNEL_TYPE_ACT_FRONT => AudioChannelType::Front,
            sys::AUDIO_CHANNEL_TYPE_ACT_SIDE => AudioChannelType::Side,
            sys::AUDIO_CHANNEL_TYPE_ACT_BACK => AudioChannelType::Back,
            sys::AUDIO_CHANNEL_TYPE_ACT_LFE => AudioChannelType::Lfe,
            sys::AUDIO_CHANNEL_TYPE_ACT_TOP => AudioChannelType::Top,
            sys::AUDIO_CHANNEL_TYPE_ACT_FRONT_TOP => AudioChannelType::FrontTop,
            sys::AUDIO_CHANNEL_TYPE_ACT_SIDE_TOP => AudioChannelType::SideTop,
            sys::AUDIO_CHANNEL_TYPE_ACT_BACK_TOP => AudioChannelType::BackTop,
            sys::AUDIO_CHANNEL_TYPE_ACT_BOTTOM => AudioChannelType::Bottom,
            sys::AUDIO_CHANNEL_TYPE_ACT_FRONT_BOTTOM => AudioChannelType::FrontBottom,
            sys::AUDIO_CHANNEL_TYPE_ACT_SIDE_BOTTOM => AudioChannelType::SideBottom,
            sys::AUDIO_CHANNEL_TYPE_ACT_BACK_BOTTOM => AudioChannelType::BackBottom,
            other => AudioChannelType::Unknown(other),
        }
    }
    pub fn to_sys(self) -> sys::AUDIO_CHANNEL_TYPE {
        match self {
            AudioChannelType::None => sys::AUDIO_CHANNEL_TYPE_ACT_NONE,
            AudioChannelType::Front => sys::AUDIO_CHANNEL_TYPE_ACT_FRONT,
            AudioChannelType::Side => sys::AUDIO_CHANNEL_TYPE_ACT_SIDE,
            AudioChannelType::Back => sys::AUDIO_CHANNEL_TYPE_ACT_BACK,
            AudioChannelType::Lfe => sys::AUDIO_CHANNEL_TYPE_ACT_LFE,
            AudioChannelType::Top => sys::AUDIO_CHANNEL_TYPE_ACT_TOP,
            AudioChannelType::FrontTop => sys::AUDIO_CHANNEL_TYPE_ACT_FRONT_TOP,
            AudioChannelType::SideTop => sys::AUDIO_CHANNEL_TYPE_ACT_SIDE_TOP,
            AudioChannelType::BackTop => sys::AUDIO_CHANNEL_TYPE_ACT_BACK_TOP,
            AudioChannelType::Bottom => sys::AUDIO_CHANNEL_TYPE_ACT_BOTTOM,
            AudioChannelType::FrontBottom => sys::AUDIO_CHANNEL_TYPE_ACT_FRONT_BOTTOM,
            AudioChannelType::SideBottom => sys::AUDIO_CHANNEL_TYPE_ACT_SIDE_BOTTOM,
            AudioChannelType::BackBottom => sys::AUDIO_CHANNEL_TYPE_ACT_BACK_BOTTOM,
            AudioChannelType::Unknown(v) => v,
        }
    }
}

/// Wrapper for `FILE_FORMAT` (FF_* in FDK_audio.h:121).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum FileFormat {
    Unknown = sys::FILE_FORMAT_FF_UNKNOWN as i32,
    Raw = sys::FILE_FORMAT_FF_RAW as i32,
    Mp43gp = sys::FILE_FORMAT_FF_MP4_3GPP as i32,
    Mp4f = sys::FILE_FORMAT_FF_MP4_MP4F as i32,
    RawPackets = sys::FILE_FORMAT_FF_RAWPACKETS as i32,
    UnknownValue(i32),
}

impl FileFormat {
    pub fn from_sys(v: sys::FILE_FORMAT) -> Self {
        match v {
            sys::FILE_FORMAT_FF_UNKNOWN => FileFormat::Unknown,
            sys::FILE_FORMAT_FF_RAW => FileFormat::Raw,
            sys::FILE_FORMAT_FF_MP4_3GPP => FileFormat::Mp43gp,
            sys::FILE_FORMAT_FF_MP4_MP4F => FileFormat::Mp4f,
            sys::FILE_FORMAT_FF_RAWPACKETS => FileFormat::RawPackets,
            other => FileFormat::UnknownValue(other),
        }
    }
    pub fn to_sys(self) -> sys::FILE_FORMAT {
        match self {
            FileFormat::Unknown => sys::FILE_FORMAT_FF_UNKNOWN,
            FileFormat::Raw => sys::FILE_FORMAT_FF_RAW,
            FileFormat::Mp43gp => sys::FILE_FORMAT_FF_MP4_3GPP,
            FileFormat::Mp4f => sys::FILE_FORMAT_FF_MP4_MP4F,
            FileFormat::RawPackets => sys::FILE_FORMAT_FF_RAWPACKETS,
            FileFormat::UnknownValue(v) => v,
        }
    }
}

/// Wrapper for `SBR_PS_SIGNALING` (SIG_* in FDK_audio.h:282).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum SbrSignaling {
    Unknown = sys::SBR_PS_SIGNALING_SIG_UNKNOWN as i32,
    Implicit = sys::SBR_PS_SIGNALING_SIG_IMPLICIT as i32,
    ExplicitBwCompatible = sys::SBR_PS_SIGNALING_SIG_EXPLICIT_BW_COMPATIBLE as i32,
    ExplicitHierarchical = sys::SBR_PS_SIGNALING_SIG_EXPLICIT_HIERARCHICAL as i32,
    UnknownValue(i32),
}

impl SbrSignaling {
    pub fn from_sys(v: sys::SBR_PS_SIGNALING) -> Self {
        match v {
            sys::SBR_PS_SIGNALING_SIG_UNKNOWN => SbrSignaling::Unknown,
            sys::SBR_PS_SIGNALING_SIG_IMPLICIT => SbrSignaling::Implicit,
            sys::SBR_PS_SIGNALING_SIG_EXPLICIT_BW_COMPATIBLE => SbrSignaling::ExplicitBwCompatible,
            sys::SBR_PS_SIGNALING_SIG_EXPLICIT_HIERARCHICAL => SbrSignaling::ExplicitHierarchical,
            other => SbrSignaling::UnknownValue(other),
        }
    }
    pub fn to_sys(self) -> sys::SBR_PS_SIGNALING {
        match self {
            SbrSignaling::Unknown => sys::SBR_PS_SIGNALING_SIG_UNKNOWN,
            SbrSignaling::Implicit => sys::SBR_PS_SIGNALING_SIG_IMPLICIT,
            SbrSignaling::ExplicitBwCompatible => sys::SBR_PS_SIGNALING_SIG_EXPLICIT_BW_COMPATIBLE,
            SbrSignaling::ExplicitHierarchical => sys::SBR_PS_SIGNALING_SIG_EXPLICIT_HIERARCHICAL,
            SbrSignaling::UnknownValue(v) => v,
        }
    }
}

// ---------------------------------------------------------------------------
// Decoder
// ---------------------------------------------------------------------------
#[derive(Debug)]
pub struct Decoder {
    handle: sys::HANDLE_AACDECODER,
}

unsafe impl Send for Decoder {}
unsafe impl Sync for Decoder {}

impl Decoder {
    /// Open decoder with given transport and 1 layer (common case). Panics if allocation fails.
    pub fn new(transport: Transport) -> Self {
        Self::with_layers(transport, 1)
    }

    /// Open decoder with explicit number of transport layers. Panics if allocation fails.
    pub fn with_layers(transport: Transport, nr_of_layers: u32) -> Self {
        Self::try_with_layers(transport, nr_of_layers).expect("aacDecoder_Open failed")
    }

    /// Try to open decoder, returning error if allocation fails (null handle).
    pub fn try_new(transport: Transport) -> Result<Self, DecoderError> {
        Self::try_with_layers(transport, 1)
    }

    /// Try to open decoder with explicit layers, returning error on null handle.
    pub fn try_with_layers(transport: Transport, nr_of_layers: u32) -> Result<Self, DecoderError> {
        let handle = unsafe { sys::aacDecoder_Open(transport.to_sys(), nr_of_layers as c_uint) };
        if handle.is_null() {
            Err(DecoderError(sys::AAC_DECODER_ERROR_AAC_DEC_OUT_OF_MEMORY))
        } else {
            Ok(Decoder { handle })
        }
    }

    /// Check if handle is valid (non-null). Underlying C returns null on failure.
    pub fn is_valid(&self) -> bool {
        !self.handle.is_null()
    }

    /// Explicitly close decoder, freeing resources. Consumes `self` so `Drop` won't double-close.
    pub fn close(mut self) {
        if !self.handle.is_null() {
            unsafe { sys::aacDecoder_Close(self.handle) };
            self.handle = std::ptr::null_mut();
        }
        // Prevent Drop from closing again – handle is now null, Drop will be no-op.
        std::mem::forget(self);
    }

    /// Explicitly configure decoder with raw ASC/SMC.
    pub fn config_raw(&mut self, audio_specific_config: &[u8]) -> Result<(), DecoderError> {
        unsafe {
            let mut asc_ptr = audio_specific_config.as_ptr() as *mut u8;
            let asc_len = audio_specific_config.len() as c_uint;
            check(sys::aacDecoder_ConfigRaw(
                self.handle,
                &mut asc_ptr as *mut _,
                &asc_len as *const _,
            ))
        }
    }

    /// Multi-layer variant of `config_raw` – pass multiple ASCs for `nrOfLayers > 1`.
    /// `configs` length must equal number of layers the decoder was opened with.
    pub fn config_raw_multi(&mut self, configs: &[&[u8]]) -> Result<(), DecoderError> {
        if configs.is_empty() {
            return Ok(());
        }
        let mut ptrs: Vec<*mut u8> = configs.iter().map(|c| c.as_ptr() as *mut u8).collect();
        let lens: Vec<c_uint> = configs.iter().map(|c| c.len() as c_uint).collect();
        unsafe {
            check(sys::aacDecoder_ConfigRaw(
                self.handle,
                ptrs.as_mut_ptr(),
                lens.as_ptr(),
            ))
        }
    }

    /// Submit raw ISO base media file format boxes (for BMFF parsing).
    pub fn raw_isobmff_data(&mut self, data: &[u8]) -> Result<(), DecoderError> {
        unsafe {
            check(sys::aacDecoder_RawISOBMFFData(
                self.handle,
                data.as_ptr() as *mut u8,
                data.len() as c_uint,
            ))
        }
    }

    /// Generic param setter.
    pub fn set_param(&mut self, param: sys::AACDEC_PARAM, value: i32) -> Result<(), DecoderError> {
        unsafe { check(sys::aacDecoder_SetParam(self.handle, param, value)) }
    }

    // Convenience wrappers mirroring C++ docs.
    pub fn set_min_output_channels(&mut self, channels: usize) -> Result<(), DecoderError> {
        self.set_param(
            sys::AACDEC_PARAM_AAC_PCM_MIN_OUTPUT_CHANNELS,
            channels as i32,
        )
    }

    pub fn set_max_output_channels(&mut self, channels: usize) -> Result<(), DecoderError> {
        self.set_param(
            sys::AACDEC_PARAM_AAC_PCM_MAX_OUTPUT_CHANNELS,
            channels as i32,
        )
    }

    pub fn set_dual_channel_output_mode(&mut self, mode: i32) -> Result<(), DecoderError> {
        self.set_param(sys::AACDEC_PARAM_AAC_PCM_DUAL_CHANNEL_OUTPUT_MODE, mode)
    }

    pub fn set_output_channel_mapping(&mut self, mapping: i32) -> Result<(), DecoderError> {
        self.set_param(sys::AACDEC_PARAM_AAC_PCM_OUTPUT_CHANNEL_MAPPING, mapping)
    }

    pub fn set_limiter_enable(&mut self, enable: i32) -> Result<(), DecoderError> {
        self.set_param(sys::AACDEC_PARAM_AAC_PCM_LIMITER_ENABLE, enable)
    }

    pub fn set_limiter_attack_time(&mut self, ms: i32) -> Result<(), DecoderError> {
        self.set_param(sys::AACDEC_PARAM_AAC_PCM_LIMITER_ATTACK_TIME, ms)
    }

    pub fn set_limiter_release_time(&mut self, ms: i32) -> Result<(), DecoderError> {
        self.set_param(sys::AACDEC_PARAM_AAC_PCM_LIMITER_RELEAS_TIME, ms)
    }

    pub fn set_conceal_method(&mut self, method: i32) -> Result<(), DecoderError> {
        self.set_param(sys::AACDEC_PARAM_AAC_CONCEAL_METHOD, method)
    }

    pub fn set_drc_boost(&mut self, factor: i32) -> Result<(), DecoderError> {
        self.set_param(sys::AACDEC_PARAM_AAC_DRC_BOOST_FACTOR, factor)
    }

    pub fn set_drc_attenuation(&mut self, factor: i32) -> Result<(), DecoderError> {
        self.set_param(sys::AACDEC_PARAM_AAC_DRC_ATTENUATION_FACTOR, factor)
    }

    pub fn set_drc_reference_level(&mut self, level: i32) -> Result<(), DecoderError> {
        self.set_param(sys::AACDEC_PARAM_AAC_DRC_REFERENCE_LEVEL, level)
    }

    pub fn set_drc_heavy_compression(&mut self, enable: i32) -> Result<(), DecoderError> {
        self.set_param(sys::AACDEC_PARAM_AAC_DRC_HEAVY_COMPRESSION, enable)
    }

    pub fn set_qmf_lowpower(&mut self, enable: i32) -> Result<(), DecoderError> {
        self.set_param(sys::AACDEC_PARAM_AAC_QMF_LOWPOWER, enable)
    }
    pub fn clear_buffer(&mut self) -> Result<(), DecoderError> {
        self.set_param(sys::AACDEC_PARAM_AAC_TPDEC_CLEAR_BUFFER, 1)
    }

    pub fn set_metadata_profile(&mut self, profile: i32) -> Result<(), DecoderError> {
        self.set_param(sys::AACDEC_PARAM_AAC_METADATA_PROFILE, profile)
    }

    pub fn set_metadata_expiry_time(&mut self, ms: i32) -> Result<(), DecoderError> {
        self.set_param(sys::AACDEC_PARAM_AAC_METADATA_EXPIRY_TIME, ms)
    }

    pub fn set_drc_default_presentation_mode(&mut self, mode: i32) -> Result<(), DecoderError> {
        self.set_param(sys::AACDEC_PARAM_AAC_DRC_DEFAULT_PRESENTATION_MODE, mode)
    }

    pub fn set_drc_enc_target_level(&mut self, level: i32) -> Result<(), DecoderError> {
        self.set_param(sys::AACDEC_PARAM_AAC_DRC_ENC_TARGET_LEVEL, level)
    }

    pub fn set_unidrc_set_effect(&mut self, effect: i32) -> Result<(), DecoderError> {
        self.set_param(sys::AACDEC_PARAM_AAC_UNIDRC_SET_EFFECT, effect)
    }

    pub fn set_unidrc_album_mode(&mut self, enable: i32) -> Result<(), DecoderError> {
        self.set_param(sys::AACDEC_PARAM_AAC_UNIDRC_ALBUM_MODE, enable)
    }

    /// Initialize ancillary data buffer. Must be called before decoding if you want ancillary data.
    pub fn anc_data_init(&mut self, buffer: &mut [u8]) -> Result<(), DecoderError> {
        unsafe {
            check(sys::aacDecoder_AncDataInit(
                self.handle,
                buffer.as_mut_ptr(),
                buffer.len() as c_int,
            ))
        }
    }

    /// Retrieve one ancillary data element by index. Returns (ptr, size) as slice reference borrowed from decoder.
    /// Safety: returned slice is valid until next decode call.
    pub fn anc_data_get(&mut self, index: usize) -> Result<&[u8], DecoderError> {
        unsafe {
            let mut ptr: *mut u8 = std::ptr::null_mut();
            let mut size: c_int = 0;
            check(sys::aacDecoder_AncDataGet(
                self.handle,
                index as c_int,
                &mut ptr as *mut _,
                &mut size as *mut _,
            ))?;
            if ptr.is_null() || size <= 0 {
                return Ok(&[]);
            }
            Ok(std::slice::from_raw_parts(ptr as *const u8, size as usize))
        }
    }

    /// Get free bytes inside decoder internal buffer.
    pub fn get_free_bytes(&self) -> Result<u32, DecoderError> {
        let mut free: c_uint = 0;
        unsafe {
            check(sys::aacDecoder_GetFreeBytes(
                self.handle,
                &mut free as *mut _,
            ))?;
        }
        Ok(free)
    }

    pub fn fill(&mut self, data: &[u8]) -> Result<usize, DecoderError> {
        unsafe {
            let mut data_ptr = data.as_ptr() as *mut u8;
            let data_len = data.len() as c_uint;
            let mut bytes_valid: c_uint = data_len;
            check(sys::aacDecoder_Fill(
                self.handle,
                &mut data_ptr as *mut _,
                &data_len as *const _,
                &mut bytes_valid as *mut _,
            ))?;
            Ok(data.len() - bytes_valid as usize)
        }
    }

    /// Multi-layer variant of `fill` – pass slices per transport layer.
    /// For `nrOfLayers > 1` opened decoders; normally `&[single_slice]` equals `fill`.
    pub fn fill_multi(&mut self, data: &[&[u8]]) -> Result<usize, DecoderError> {
        if data.is_empty() {
            return Ok(0);
        }
        if data.len() == 1 {
            return self.fill(data[0]);
        }
        let mut ptrs: Vec<*mut u8> = data.iter().map(|d| d.as_ptr() as *mut u8).collect();
        let lens: Vec<c_uint> = data.iter().map(|d| d.len() as c_uint).collect();
        let total: usize = data.iter().map(|d| d.len()).sum();
        let mut bytes_valid: c_uint = total as c_uint;
        unsafe {
            check(sys::aacDecoder_Fill(
                self.handle,
                ptrs.as_mut_ptr(),
                lens.as_ptr(),
                &mut bytes_valid as *mut _,
            ))?;
        }
        Ok(total - bytes_valid as usize)
    }

    /// Decode one frame with given flags (bitwise OR of DEC_*). Use 0 for normal decode.
    pub fn decode_frame_with_flags(
        &mut self,
        pcm: &mut [i16],
        flags: u32,
    ) -> Result<(), DecoderError> {
        unsafe {
            check(sys::aacDecoder_DecodeFrame(
                self.handle,
                pcm.as_mut_ptr(),
                pcm.len() as c_int,
                flags as c_uint,
            ))
        }
    }

    pub fn decode_frame(&mut self, pcm: &mut [i16]) -> Result<(), DecoderError> {
        self.decode_frame_with_flags(pcm, 0)
    }

    /// Conceal: generate substitute signal for one lost frame (no input consumed).
    pub fn conceal_frame(&mut self, pcm: &mut [i16]) -> Result<(), DecoderError> {
        self.decode_frame_with_flags(pcm, DEC_CONCEAL)
    }

    /// Flush filterbanks – get delayed audio without new input.
    pub fn flush_frame(&mut self, pcm: &mut [i16]) -> Result<(), DecoderError> {
        self.decode_frame_with_flags(pcm, DEC_FLUSH)
    }

    /// Signal discontinuous bitstream (e.g., seek).
    pub fn decode_frame_with_intr(&mut self, pcm: &mut [i16]) -> Result<(), DecoderError> {
        self.decode_frame_with_flags(pcm, DEC_INTR)
    }

    /// Clear history – discontinuities possible.
    pub fn decode_frame_clear_hist(&mut self, pcm: &mut [i16]) -> Result<(), DecoderError> {
        self.decode_frame_with_flags(pcm, DEC_CLRHIST)
    }

    pub fn decoded_frame_size(&self) -> usize {
        let info = self.stream_info();
        info.numChannels as usize * info.frameSize as usize
    }

    pub fn stream_info(&self) -> &StreamInfo {
        unsafe { &*sys::aacDecoder_GetStreamInfo(self.handle) }
    }

    /// Channel type mapping as described in `CStreamInfo::pChannelType` (see FDK_audio.h).
    /// Returns slice of length `numChannels`, each entry is an `AUDIO_CHANNEL_TYPE`.
    pub fn channel_types(&self) -> &[sys::AUDIO_CHANNEL_TYPE] {
        let info = self.stream_info();
        if info.pChannelType.is_null() || info.numChannels <= 0 {
            return &[];
        }
        unsafe { std::slice::from_raw_parts(info.pChannelType, info.numChannels as usize) }
    }

    /// Channel indices as described in `CStreamInfo::pChannelIndices`.
    pub fn channel_indices(&self) -> &[u8] {
        let info = self.stream_info();
        if info.pChannelIndices.is_null() || info.numChannels <= 0 {
            return &[];
        }
        unsafe { std::slice::from_raw_parts(info.pChannelIndices, info.numChannels as usize) }
    }
    /// Typed variant of `channel_types` – maps raw `AUDIO_CHANNEL_TYPE` to `AudioChannelType` enum.
    pub fn channel_types_typed(&self) -> Vec<AudioChannelType> {
        self.channel_types()
            .iter()
            .copied()
            .map(AudioChannelType::from_sys)
            .collect()
    }

    /// Helper: check if last decode error produced valid (concealed) output.
    pub fn is_output_valid(err: Result<(), DecoderError>) -> bool {
        match err {
            Ok(()) => true,
            Err(e) => e.is_output_valid(),
        }
    }
}

impl Drop for Decoder {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe {
                sys::aacDecoder_Close(self.handle);
            }
        }
    }
}

/// Retrieve decoder library info.
pub fn get_lib_info() -> Result<LibInfo, DecoderError> {
    let mut info = MaybeUninit::<LibInfo>::uninit();
    let ret = unsafe { sys::aacDecoder_GetLibInfo(info.as_mut_ptr()) };
    if ret == 0 {
        Ok(unsafe { info.assume_init() })
    } else {
        Err(DecoderError(sys::AAC_DECODER_ERROR_AAC_DEC_UNKNOWN))
    }
}

// Keep old name alias for compatibility – already defined above via pub use.
// Provide helper functions mirroring macros
pub fn is_init_error(err: DecoderError) -> bool {
    err.is_init_error()
}
pub fn is_decode_error(err: DecoderError) -> bool {
    err.is_decode_error_flag()
}
pub fn is_output_valid_err(err: DecoderError) -> bool {
    err.is_output_valid()
}
pub fn is_sync_error(err: DecoderError) -> bool {
    err.is_sync_error()
}
pub fn is_anc_error(err: DecoderError) -> bool {
    err.is_anc_error()
}
