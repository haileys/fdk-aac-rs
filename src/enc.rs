use std::cmp;
use std::fmt::{self, Debug, Display};
use std::mem::{self, MaybeUninit};
use std::os::raw::{c_int, c_uint, c_void};
use std::ptr;

use fdk_aac_sys as sys;

pub use sys::AACENC_InfoStruct as InfoStruct;
pub use sys::LIB_INFO as LibInfo;

// ---------------------------------------------------------------------------
// Error
// ---------------------------------------------------------------------------
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct EncoderError(pub sys::AACENC_ERROR);

impl EncoderError {
    pub const INVALID_HANDLE: EncoderError = EncoderError(sys::AACENC_ERROR_AACENC_INVALID_HANDLE);
    pub const MEMORY_ERROR: EncoderError = EncoderError(sys::AACENC_ERROR_AACENC_MEMORY_ERROR);
    pub const UNSUPPORTED_PARAMETER: EncoderError =
        EncoderError(sys::AACENC_ERROR_AACENC_UNSUPPORTED_PARAMETER);
    pub const INVALID_CONFIG: EncoderError = EncoderError(sys::AACENC_ERROR_AACENC_INVALID_CONFIG);
    pub const INIT_ERROR: EncoderError = EncoderError(sys::AACENC_ERROR_AACENC_INIT_ERROR);
    pub const INIT_AAC_ERROR: EncoderError = EncoderError(sys::AACENC_ERROR_AACENC_INIT_AAC_ERROR);
    pub const INIT_SBR_ERROR: EncoderError = EncoderError(sys::AACENC_ERROR_AACENC_INIT_SBR_ERROR);
    pub const INIT_TP_ERROR: EncoderError = EncoderError(sys::AACENC_ERROR_AACENC_INIT_TP_ERROR);
    pub const INIT_META_ERROR: EncoderError =
        EncoderError(sys::AACENC_ERROR_AACENC_INIT_META_ERROR);
    pub const INIT_MPS_ERROR: EncoderError = EncoderError(sys::AACENC_ERROR_AACENC_INIT_MPS_ERROR);
    pub const ENCODE_ERROR: EncoderError = EncoderError(sys::AACENC_ERROR_AACENC_ENCODE_ERROR);
    pub const ENCODE_EOF: EncoderError = EncoderError(sys::AACENC_ERROR_AACENC_ENCODE_EOF);

    pub fn code(self) -> sys::AACENC_ERROR {
        self.0
    }
    pub fn is_eof(self) -> bool {
        self.0 == sys::AACENC_ERROR_AACENC_ENCODE_EOF
    }

    fn message(&self) -> &'static str {
        match self.0 {
            sys::AACENC_ERROR_AACENC_OK => "Ok",
            sys::AACENC_ERROR_AACENC_INVALID_HANDLE => {
                "Handle passed to function call was invalid."
            }
            sys::AACENC_ERROR_AACENC_MEMORY_ERROR => "Memory allocation failed.",
            sys::AACENC_ERROR_AACENC_UNSUPPORTED_PARAMETER => "Parameter not available.",
            sys::AACENC_ERROR_AACENC_INVALID_CONFIG => "Configuration not provided.",
            sys::AACENC_ERROR_AACENC_INIT_ERROR => "General initialization error.",
            sys::AACENC_ERROR_AACENC_INIT_AAC_ERROR => "AAC library initialization error.",
            sys::AACENC_ERROR_AACENC_INIT_SBR_ERROR => "SBR library initialization error.",
            sys::AACENC_ERROR_AACENC_INIT_TP_ERROR => "Transport library initialization error.",
            sys::AACENC_ERROR_AACENC_INIT_META_ERROR => "Meta data library initialization error.",
            sys::AACENC_ERROR_AACENC_INIT_MPS_ERROR => "MPS library initialization error.",
            sys::AACENC_ERROR_AACENC_ENCODE_ERROR => {
                "The encoding process was interrupted by an unexpected error."
            }
            sys::AACENC_ERROR_AACENC_ENCODE_EOF => "End of file reached.",
            _ => "Unknown error",
        }
    }
}

impl Debug for EncoderError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "EncoderError {{ code: {:?}, message: {:?} }}",
            self.0 as c_int,
            self.message()
        )
    }
}

impl Display for EncoderError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.message())
    }
}

impl std::error::Error for EncoderError {}

fn check(e: sys::AACENC_ERROR) -> Result<(), EncoderError> {
    if e == sys::AACENC_ERROR_AACENC_OK {
        Ok(())
    } else {
        Err(EncoderError(e))
    }
}

// ---------------------------------------------------------------------------
// Handle
// ---------------------------------------------------------------------------
struct EncoderHandle {
    ptr: sys::HANDLE_AACENCODER,
}

unsafe impl Send for EncoderHandle {}
unsafe impl Sync for EncoderHandle {}

impl EncoderHandle {
    pub fn alloc(max_modules: usize, max_channels: usize) -> Result<Self, EncoderError> {
        let mut ptr: sys::HANDLE_AACENCODER = ptr::null_mut();
        check(unsafe {
            sys::aacEncOpen(
                &mut ptr as *mut _,
                max_modules as c_uint,
                max_channels as c_uint,
            )
        })?;
        Ok(EncoderHandle { ptr })
    }
}

impl Drop for EncoderHandle {
    fn drop(&mut self) {
        unsafe {
            sys::aacEncClose(&mut self.ptr as *mut _);
        }
    }
}

// ---------------------------------------------------------------------------
// Enums
// ---------------------------------------------------------------------------
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BitRate {
    Cbr(u32),
    VbrVeryLow,
    VbrLow,
    VbrMedium,
    VbrHigh,
    VbrVeryHigh,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChannelMode {
    Mono,                // MODE_1  C
    Stereo,              // MODE_2  L+R
    Mode1_2,             // 3 ch  C L+R
    Mode1_2_1,           // 4 ch  C L+R Rear
    Mode1_2_2,           // 5 ch  C L+R LS+RS
    Mode1_2_2_1,         // 6 ch  C L+R LS+RS LFE  (5.1)
    Mode1_2_2_2_1,       // 8 ch  C LC+RC L+R LS+RS LFE (7.1)
    Mode6_1,             // 7 ch  C L+R LS+RS Crear LFE (6.1)
    Mode7_1Back,         // 8 ch  C L+R LS+RS Lrear+Rrear LFE (7.1 back)
    Mode7_1TopFront,     // 8 ch  C L+R LS+RS LFE Ltop+Rtop
    Mode7_1RearSurround, // 8 ch  (channel config 0)
    Mode7_1FrontCenter,  // 8 ch  (channel config 0)
    Mode212,             // ELDv2 212
}

impl ChannelMode {
    pub fn channel_count(self) -> usize {
        match self {
            ChannelMode::Mono => 1,
            ChannelMode::Stereo => 2,
            ChannelMode::Mode1_2 => 3,
            ChannelMode::Mode1_2_1 => 4,
            ChannelMode::Mode1_2_2 => 5,
            ChannelMode::Mode1_2_2_1 => 6,
            ChannelMode::Mode1_2_2_2_1 => 8,
            ChannelMode::Mode6_1 => 7,
            ChannelMode::Mode7_1Back => 8,
            ChannelMode::Mode7_1TopFront => 8,
            ChannelMode::Mode7_1RearSurround => 8,
            ChannelMode::Mode7_1FrontCenter => 8,
            ChannelMode::Mode212 => 2,
        }
    }
    pub fn to_sys(self) -> u32 {
        match self {
            ChannelMode::Mono => sys::CHANNEL_MODE_MODE_1 as u32,
            ChannelMode::Stereo => sys::CHANNEL_MODE_MODE_2 as u32,
            ChannelMode::Mode1_2 => sys::CHANNEL_MODE_MODE_1_2 as u32,
            ChannelMode::Mode1_2_1 => sys::CHANNEL_MODE_MODE_1_2_1 as u32,
            ChannelMode::Mode1_2_2 => sys::CHANNEL_MODE_MODE_1_2_2 as u32,
            ChannelMode::Mode1_2_2_1 => sys::CHANNEL_MODE_MODE_1_2_2_1 as u32,
            ChannelMode::Mode1_2_2_2_1 => sys::CHANNEL_MODE_MODE_1_2_2_2_1 as u32,
            ChannelMode::Mode6_1 => sys::CHANNEL_MODE_MODE_6_1 as u32,
            ChannelMode::Mode7_1Back => sys::CHANNEL_MODE_MODE_7_1_BACK as u32,
            ChannelMode::Mode7_1TopFront => sys::CHANNEL_MODE_MODE_7_1_TOP_FRONT as u32,
            ChannelMode::Mode7_1RearSurround => sys::CHANNEL_MODE_MODE_7_1_REAR_SURROUND as u32,
            ChannelMode::Mode7_1FrontCenter => sys::CHANNEL_MODE_MODE_7_1_FRONT_CENTER as u32,
            ChannelMode::Mode212 => sys::CHANNEL_MODE_MODE_212 as u32,
        }
    }
    pub fn from_sys(v: u32) -> Option<Self> {
        match v as i32 {
            x if x == sys::CHANNEL_MODE_MODE_1 => Some(ChannelMode::Mono),
            x if x == sys::CHANNEL_MODE_MODE_2 => Some(ChannelMode::Stereo),
            x if x == sys::CHANNEL_MODE_MODE_1_2 => Some(ChannelMode::Mode1_2),
            x if x == sys::CHANNEL_MODE_MODE_1_2_1 => Some(ChannelMode::Mode1_2_1),
            x if x == sys::CHANNEL_MODE_MODE_1_2_2 => Some(ChannelMode::Mode1_2_2),
            x if x == sys::CHANNEL_MODE_MODE_1_2_2_1 => Some(ChannelMode::Mode1_2_2_1),
            x if x == sys::CHANNEL_MODE_MODE_1_2_2_2_1 => Some(ChannelMode::Mode1_2_2_2_1),
            x if x == sys::CHANNEL_MODE_MODE_6_1 => Some(ChannelMode::Mode6_1),
            x if x == sys::CHANNEL_MODE_MODE_7_1_BACK => Some(ChannelMode::Mode7_1Back),
            x if x == sys::CHANNEL_MODE_MODE_7_1_TOP_FRONT => Some(ChannelMode::Mode7_1TopFront),
            x if x == sys::CHANNEL_MODE_MODE_7_1_REAR_SURROUND => {
                Some(ChannelMode::Mode7_1RearSurround)
            }
            x if x == sys::CHANNEL_MODE_MODE_7_1_FRONT_CENTER => {
                Some(ChannelMode::Mode7_1FrontCenter)
            }
            x if x == sys::CHANNEL_MODE_MODE_212 => Some(ChannelMode::Mode212),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioObjectType {
    /// MPEG-4 AAC Low Complexity. Value: 2
    Mpeg4LowComplexity,
    /// MPEG-4 AAC Low Complexity with Spectral Band Replication (HE-AAC). Value: 5
    Mpeg4HeAac,
    /// MPEG-4 AAC Low Complexity with Spectral Band Replication and Parametric Stereo (HE-AAC v2). Value: 29
    Mpeg4HeAacV2,
    /// MPEG-4 AAC Low-Delay. Value: 23
    Mpeg4LowDelay,
    /// MPEG-4 AAC Enhanced Low-Delay. Value: 39
    Mpeg4EnhancedLowDelay,
    /// MPEG-2 AAC Low Complexity. Value: 129
    Mpeg2Aac,
    /// MPEG-2 AAC Low Complexity with Spectral Band Replication (HE-AAC) Value: 132
    Mpeg2HeAac,
    // --- Special-purpose / niche AOTs (ported from FDK_audio.h) ---
    /// AAC Main profile. Value: 1 (AOT_AAC_MAIN) – rarely used, kept for parity
    AacMain,
    /// AAC SSR. Value: 3
    AacSsr,
    /// AAC LTP. Value: 4
    AacLtp,
    /// AAC Scalable. Value: 6
    AacScalable,
    /// TwinVQ. Value: 7
    TwinVq,
    /// CELP. Value: 8
    Celp,
    /// HVXC. Value: 9
    Hvxc,
    /// ER AAC LC. Value: 17
    ErAacLc,
    /// ER AAC LTP. Value: 19
    ErAacLtp,
    /// ER BSAC. Value: 22
    ErBsac,
    /// USAC. Value: 42 (AOT_USAC) – Unified Speech and Audio Coding
    Usac,
    /// SAOC. Value: 43 – Spatial Audio Object Coding
    Saoc,
    /// Low Delay MPEG Surround. Value: 44
    LdMpegs,
    /// SLS. Value: 38 – Scalable Lossless
    Sls,
    /// Virtual AOT for DRM (ER-AAC-SCAL without SBR). Value: 143
    DrmAac,
    /// Virtual AOT for DRM with SBR. Value: 144
    DrmSbr,
    /// Virtual AOT for DRM with SBR and PS. Value: 145
    DrmMpegPs,
    /// Virtual AOT for DRM Surround. Value: 146
    DrmSurround,
    /// Virtual AOT for DRM with USAC. Value: 147
    DrmUsac,
    /// Custom / other AOT value, e.g. AOT_AAC_MAIN=1, AOT_USAC=42, etc. Use `set_param` for full control.
    Other(i32),
}

impl AudioObjectType {
    pub fn to_sys(self) -> sys::AUDIO_OBJECT_TYPE {
        match self {
            AudioObjectType::Mpeg4LowComplexity => sys::AUDIO_OBJECT_TYPE_AOT_AAC_LC,
            AudioObjectType::Mpeg4HeAac => sys::AUDIO_OBJECT_TYPE_AOT_SBR,
            AudioObjectType::Mpeg4HeAacV2 => sys::AUDIO_OBJECT_TYPE_AOT_PS,
            AudioObjectType::Mpeg4LowDelay => sys::AUDIO_OBJECT_TYPE_AOT_ER_AAC_LD,
            AudioObjectType::Mpeg4EnhancedLowDelay => sys::AUDIO_OBJECT_TYPE_AOT_ER_AAC_ELD,
            AudioObjectType::Mpeg2Aac => sys::AUDIO_OBJECT_TYPE_AOT_MP2_AAC_LC,
            AudioObjectType::Mpeg2HeAac => sys::AUDIO_OBJECT_TYPE_AOT_MP2_SBR,
            AudioObjectType::AacMain => sys::AUDIO_OBJECT_TYPE_AOT_AAC_MAIN,
            AudioObjectType::AacSsr => sys::AUDIO_OBJECT_TYPE_AOT_AAC_SSR,
            AudioObjectType::AacLtp => sys::AUDIO_OBJECT_TYPE_AOT_AAC_LTP,
            AudioObjectType::AacScalable => sys::AUDIO_OBJECT_TYPE_AOT_AAC_SCAL,
            AudioObjectType::TwinVq => sys::AUDIO_OBJECT_TYPE_AOT_TWIN_VQ,
            AudioObjectType::Celp => sys::AUDIO_OBJECT_TYPE_AOT_CELP,
            AudioObjectType::Hvxc => sys::AUDIO_OBJECT_TYPE_AOT_HVXC,
            AudioObjectType::ErAacLc => sys::AUDIO_OBJECT_TYPE_AOT_ER_AAC_LC,
            AudioObjectType::ErAacLtp => sys::AUDIO_OBJECT_TYPE_AOT_ER_AAC_LTP,
            AudioObjectType::ErBsac => sys::AUDIO_OBJECT_TYPE_AOT_ER_BSAC,
            AudioObjectType::Usac => sys::AUDIO_OBJECT_TYPE_AOT_USAC,
            AudioObjectType::Saoc => sys::AUDIO_OBJECT_TYPE_AOT_SAOC,
            AudioObjectType::LdMpegs => sys::AUDIO_OBJECT_TYPE_AOT_LD_MPEGS,
            AudioObjectType::Sls => sys::AUDIO_OBJECT_TYPE_AOT_SLS,
            AudioObjectType::DrmAac => sys::AUDIO_OBJECT_TYPE_AOT_DRM_AAC,
            AudioObjectType::DrmSbr => sys::AUDIO_OBJECT_TYPE_AOT_DRM_SBR,
            AudioObjectType::DrmMpegPs => sys::AUDIO_OBJECT_TYPE_AOT_DRM_MPEG_PS,
            AudioObjectType::DrmSurround => sys::AUDIO_OBJECT_TYPE_AOT_DRM_SURROUND,
            AudioObjectType::DrmUsac => sys::AUDIO_OBJECT_TYPE_AOT_DRM_USAC,
            AudioObjectType::Other(v) => v as sys::AUDIO_OBJECT_TYPE,
        }
    }
    pub fn from_sys(v: sys::AUDIO_OBJECT_TYPE) -> Self {
        match v {
            x if x == sys::AUDIO_OBJECT_TYPE_AOT_AAC_LC => AudioObjectType::Mpeg4LowComplexity,
            x if x == sys::AUDIO_OBJECT_TYPE_AOT_SBR => AudioObjectType::Mpeg4HeAac,
            x if x == sys::AUDIO_OBJECT_TYPE_AOT_PS => AudioObjectType::Mpeg4HeAacV2,
            x if x == sys::AUDIO_OBJECT_TYPE_AOT_ER_AAC_LD => AudioObjectType::Mpeg4LowDelay,
            x if x == sys::AUDIO_OBJECT_TYPE_AOT_ER_AAC_ELD => {
                AudioObjectType::Mpeg4EnhancedLowDelay
            }
            x if x == sys::AUDIO_OBJECT_TYPE_AOT_MP2_AAC_LC => AudioObjectType::Mpeg2Aac,
            x if x == sys::AUDIO_OBJECT_TYPE_AOT_MP2_SBR => AudioObjectType::Mpeg2HeAac,
            x if x == sys::AUDIO_OBJECT_TYPE_AOT_AAC_MAIN => AudioObjectType::AacMain,
            x if x == sys::AUDIO_OBJECT_TYPE_AOT_AAC_SSR => AudioObjectType::AacSsr,
            x if x == sys::AUDIO_OBJECT_TYPE_AOT_AAC_LTP => AudioObjectType::AacLtp,
            x if x == sys::AUDIO_OBJECT_TYPE_AOT_AAC_SCAL => AudioObjectType::AacScalable,
            x if x == sys::AUDIO_OBJECT_TYPE_AOT_TWIN_VQ => AudioObjectType::TwinVq,
            x if x == sys::AUDIO_OBJECT_TYPE_AOT_CELP => AudioObjectType::Celp,
            x if x == sys::AUDIO_OBJECT_TYPE_AOT_HVXC => AudioObjectType::Hvxc,
            x if x == sys::AUDIO_OBJECT_TYPE_AOT_ER_AAC_LC => AudioObjectType::ErAacLc,
            x if x == sys::AUDIO_OBJECT_TYPE_AOT_ER_AAC_LTP => AudioObjectType::ErAacLtp,
            x if x == sys::AUDIO_OBJECT_TYPE_AOT_ER_BSAC => AudioObjectType::ErBsac,
            x if x == sys::AUDIO_OBJECT_TYPE_AOT_USAC => AudioObjectType::Usac,
            x if x == sys::AUDIO_OBJECT_TYPE_AOT_SAOC => AudioObjectType::Saoc,
            x if x == sys::AUDIO_OBJECT_TYPE_AOT_LD_MPEGS => AudioObjectType::LdMpegs,
            x if x == sys::AUDIO_OBJECT_TYPE_AOT_SLS => AudioObjectType::Sls,
            x if x == sys::AUDIO_OBJECT_TYPE_AOT_DRM_AAC => AudioObjectType::DrmAac,
            x if x == sys::AUDIO_OBJECT_TYPE_AOT_DRM_SBR => AudioObjectType::DrmSbr,
            x if x == sys::AUDIO_OBJECT_TYPE_AOT_DRM_MPEG_PS => AudioObjectType::DrmMpegPs,
            x if x == sys::AUDIO_OBJECT_TYPE_AOT_DRM_SURROUND => AudioObjectType::DrmSurround,
            x if x == sys::AUDIO_OBJECT_TYPE_AOT_DRM_USAC => AudioObjectType::DrmUsac,
            other => AudioObjectType::Other(other),
        }
    }
    /// Mirrors `IS_USAC(aot)` macro in FDK_audio.h – true if AOT is USAC (42).
    pub fn is_usac(self) -> bool {
        self.to_sys() == sys::AUDIO_OBJECT_TYPE_AOT_USAC
    }
    /// Mirrors `IS_LOWDELAY(aot)` – true for ER_AAC_LD (23) or ER_AAC_ELD (39).
    pub fn is_lowdelay(self) -> bool {
        matches!(
            self.to_sys(),
            sys::AUDIO_OBJECT_TYPE_AOT_ER_AAC_LD | sys::AUDIO_OBJECT_TYPE_AOT_ER_AAC_ELD
        )
    }
    /// Mirrors `CAN_DO_PS(aot)` – true if PS can be used with this AOT.
    pub fn can_do_ps(self) -> bool {
        matches!(
            self.to_sys(),
            sys::AUDIO_OBJECT_TYPE_AOT_AAC_LC
                | sys::AUDIO_OBJECT_TYPE_AOT_SBR
                | sys::AUDIO_OBJECT_TYPE_AOT_PS
                | sys::AUDIO_OBJECT_TYPE_AOT_ER_BSAC
                | sys::AUDIO_OBJECT_TYPE_AOT_DRM_AAC
        )
    }
}

/// Free-function mirrors for raw `AUDIO_OBJECT_TYPE` values (sys).
pub fn is_usac_aot(aot: sys::AUDIO_OBJECT_TYPE) -> bool {
    aot == sys::AUDIO_OBJECT_TYPE_AOT_USAC
}
pub fn is_lowdelay_aot(aot: sys::AUDIO_OBJECT_TYPE) -> bool {
    aot == sys::AUDIO_OBJECT_TYPE_AOT_ER_AAC_LD || aot == sys::AUDIO_OBJECT_TYPE_AOT_ER_AAC_ELD
}
pub fn can_do_ps_aot(aot: sys::AUDIO_OBJECT_TYPE) -> bool {
    matches!(
        aot,
        sys::AUDIO_OBJECT_TYPE_AOT_AAC_LC
            | sys::AUDIO_OBJECT_TYPE_AOT_SBR
            | sys::AUDIO_OBJECT_TYPE_AOT_PS
            | sys::AUDIO_OBJECT_TYPE_AOT_ER_BSAC
            | sys::AUDIO_OBJECT_TYPE_AOT_DRM_AAC
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Transport {
    /// Raw access units. Value 0
    Raw,
    /// ADIF bitstream format. Value 1
    Adif,
    /// ADTS bitstream format. Value 2
    Adts,
    /// LATM with muxConfigPresent = 1. Value 6
    Latm,
    /// LATM with muxConfigPresent = 0 (out-of-band StreamMuxConfig). Value 7
    LatmOutOfBand,
    /// LOAS. Value 10
    Loas,
    /// DRM. Value 12 (see TT_DRM, encoder may not support – will return error if unsupported)
    Drm,
    /// Unknown/other transport – passes raw value through. Use `set_param` for full control.
    Unknown(i32),
}

impl Transport {
    pub fn to_sys(self) -> u32 {
        match self {
            Transport::Raw => sys::TRANSPORT_TYPE_TT_MP4_RAW as u32,
            Transport::Adif => sys::TRANSPORT_TYPE_TT_MP4_ADIF as u32,
            Transport::Adts => sys::TRANSPORT_TYPE_TT_MP4_ADTS as u32,
            Transport::Latm => sys::TRANSPORT_TYPE_TT_MP4_LATM_MCP1 as u32,
            Transport::LatmOutOfBand => sys::TRANSPORT_TYPE_TT_MP4_LATM_MCP0 as u32,
            Transport::Loas => sys::TRANSPORT_TYPE_TT_MP4_LOAS as u32,
            Transport::Drm => sys::TRANSPORT_TYPE_TT_DRM as u32,
            Transport::Unknown(v) => v as u32,
        }
    }
    pub fn from_sys(v: u32) -> Option<Self> {
        match v as i32 {
            x if x == sys::TRANSPORT_TYPE_TT_MP4_RAW => Some(Transport::Raw),
            x if x == sys::TRANSPORT_TYPE_TT_MP4_ADIF => Some(Transport::Adif),
            x if x == sys::TRANSPORT_TYPE_TT_MP4_ADTS => Some(Transport::Adts),
            x if x == sys::TRANSPORT_TYPE_TT_MP4_LATM_MCP1 => Some(Transport::Latm),
            x if x == sys::TRANSPORT_TYPE_TT_MP4_LATM_MCP0 => Some(Transport::LatmOutOfBand),
            x if x == sys::TRANSPORT_TYPE_TT_MP4_LOAS => Some(Transport::Loas),
            x if x == sys::TRANSPORT_TYPE_TT_DRM => Some(Transport::Drm),
            _ => None,
        }
    }
    /// Like `from_sys` but never returns `None` – unknown values become `Unknown(v)`.
    pub fn from_sys_lossy(v: u32) -> Self {
        Self::from_sys(v).unwrap_or(Transport::Unknown(v as i32))
    }
    /// Mirrors `TT_IS_PACKET(x)` macro in FDK_audio.h – true for packet-based transports (RAW, DRM, LATM).
    pub fn is_packet(self) -> bool {
        matches!(
            self,
            Transport::Raw | Transport::Drm | Transport::Latm | Transport::LatmOutOfBand
        )
    }
    /// Raw check for sys value (also covers Unknown with raw value).
    pub fn is_packet_sys(v: u32) -> bool {
        v as i32 == sys::TRANSPORT_TYPE_TT_MP4_RAW
            || v as i32 == sys::TRANSPORT_TYPE_TT_DRM
            || v as i32 == sys::TRANSPORT_TYPE_TT_MP4_LATM_MCP0
            || v as i32 == sys::TRANSPORT_TYPE_TT_MP4_LATM_MCP1
    }
}

/// Signaling mode for SBR/PS. See AACENC_SIGNALING_MODE docs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignalingMode {
    Implicit = 0,
    ExplicitBackwardCompatible = 1,
    ExplicitHierarchical = 2,
}

/// Channel ordering for input PCM.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChannelOrder {
    Mpeg = 0,
    Wav = 1,
}

// ---------------------------------------------------------------------------
// EncoderParams + Builder
// ---------------------------------------------------------------------------
#[derive(Debug, Clone)]
pub struct EncoderParams {
    pub bit_rate: BitRate,
    pub sample_rate: u32,
    pub transport: Transport,
    pub channels: ChannelMode,
    pub audio_object_type: AudioObjectType,
    // advanced optional params – None means leave library default
    pub afterburner: Option<bool>,
    pub sbr_mode: Option<i32>,       // -1 auto, 0 off, 1 on (ELD only)
    pub sbr_ratio: Option<u32>,      // 1 downsampled, 2 dualrate
    pub granule_length: Option<u32>, // 1024,512,480,256,240,128,120
    pub channel_order: Option<ChannelOrder>,
    pub bandwidth: Option<u32>, // 0 auto, or Hz
    pub peak_bitrate: Option<u32>,
    pub signaling_mode: Option<SignalingMode>,
    pub header_period: Option<u32>,
    pub tpsubframes: Option<u32>,
    pub audiomux_version: Option<u32>,
    pub protection: Option<bool>, // ADTS CRC
    pub ancillary_bitrate: Option<u32>,
    pub metadata_mode: Option<u32>, // 0..3
}

impl EncoderParams {
    pub fn new(
        bit_rate: BitRate,
        sample_rate: u32,
        transport: Transport,
        channels: ChannelMode,
        audio_object_type: AudioObjectType,
    ) -> Self {
        Self {
            bit_rate,
            sample_rate,
            transport,
            channels,
            audio_object_type,
            afterburner: None,
            sbr_mode: None,
            sbr_ratio: None,
            granule_length: None,
            channel_order: None,
            bandwidth: None,
            peak_bitrate: None,
            signaling_mode: None,
            header_period: None,
            tpsubframes: None,
            audiomux_version: None,
            protection: None,
            ancillary_bitrate: None,
            metadata_mode: None,
        }
    }
}

impl Default for EncoderParams {
    fn default() -> Self {
        Self::new(
            BitRate::Cbr(64000),
            44100,
            Transport::Adts,
            ChannelMode::Stereo,
            AudioObjectType::Mpeg4LowComplexity,
        )
    }
}

// Builder helper to avoid verbose struct literal when using advanced options.
pub struct EncoderBuilder {
    params: EncoderParams,
    max_modules: u32,
    max_channels: Option<u32>,
}

impl EncoderBuilder {
    pub fn new(params: EncoderParams) -> Self {
        Self {
            params,
            max_modules: 0,
            max_channels: None,
        }
    }
    pub fn max_modules(mut self, v: u32) -> Self {
        self.max_modules = v;
        self
    }
    pub fn max_channels(mut self, v: u32) -> Self {
        self.max_channels = Some(v);
        self
    }
    pub fn afterburner(mut self, v: bool) -> Self {
        self.params.afterburner = Some(v);
        self
    }
    pub fn sbr_mode(mut self, v: i32) -> Self {
        self.params.sbr_mode = Some(v);
        self
    }
    pub fn sbr_ratio(mut self, v: u32) -> Self {
        self.params.sbr_ratio = Some(v);
        self
    }
    pub fn granule_length(mut self, v: u32) -> Self {
        self.params.granule_length = Some(v);
        self
    }
    pub fn channel_order(mut self, v: ChannelOrder) -> Self {
        self.params.channel_order = Some(v);
        self
    }
    pub fn bandwidth(mut self, v: u32) -> Self {
        self.params.bandwidth = Some(v);
        self
    }
    pub fn peak_bitrate(mut self, v: u32) -> Self {
        self.params.peak_bitrate = Some(v);
        self
    }
    pub fn signaling_mode(mut self, v: SignalingMode) -> Self {
        self.params.signaling_mode = Some(v);
        self
    }
    pub fn header_period(mut self, v: u32) -> Self {
        self.params.header_period = Some(v);
        self
    }
    pub fn tpsubframes(mut self, v: u32) -> Self {
        self.params.tpsubframes = Some(v);
        self
    }
    pub fn audiomux_version(mut self, v: u32) -> Self {
        self.params.audiomux_version = Some(v);
        self
    }
    pub fn protection(mut self, v: bool) -> Self {
        self.params.protection = Some(v);
        self
    }
    pub fn ancillary_bitrate(mut self, v: u32) -> Self {
        self.params.ancillary_bitrate = Some(v);
        self
    }
    pub fn metadata_mode(mut self, v: u32) -> Self {
        self.params.metadata_mode = Some(v);
        self
    }
    pub fn build(self) -> Result<Encoder, EncoderError> {
        Encoder::new_with_capacity(self.params, self.max_modules, self.max_channels)
    }
}

/// Safe builder for `AACENC_MetaData` (DRC / loudness / downmix).
/// Special-purpose: for DAB+/DRM+ loudness control and metadata embedding.
/// Start from `Metadata::new()` (zeroed) and set desired fields, then pass
/// `&metadata.as_sys()` to `encode_with_metadata`.
#[derive(Debug, Clone, Copy)]
pub struct Metadata {
    inner: sys::AACENC_MetaData,
}

impl Default for Metadata {
    fn default() -> Self {
        Self::new()
    }
}

impl Metadata {
    /// Create zero-initialised metadata (equivalent to `memset(&meta, 0, sizeof)` in C).
    pub fn new() -> Self {
        Self {
            inner: unsafe { std::mem::zeroed() },
        }
    }
    /// Raw access.
    pub fn as_sys(&self) -> &sys::AACENC_MetaData {
        &self.inner
    }
    pub fn as_sys_mut(&mut self) -> &mut sys::AACENC_MetaData {
        &mut self.inner
    }
    pub fn into_sys(self) -> sys::AACENC_MetaData {
        self.inner
    }
    /// Set DRC and compressor profiles (see `AACENC_METADATA_DRC_PROFILE`).
    pub fn drc_profiles(
        mut self,
        drc: sys::AACENC_METADATA_DRC_PROFILE,
        comp: sys::AACENC_METADATA_DRC_PROFILE,
    ) -> Self {
        self.inner.drc_profile = drc;
        self.inner.comp_profile = comp;
        self
    }
    /// Target reference levels (scaled x*2^16, e.g. -12 dB => -12*65536).
    pub fn target_ref_levels(mut self, drc_level: i32, comp_level: i32) -> Self {
        self.inner.drc_TargetRefLevel = drc_level;
        self.inner.comp_TargetRefLevel = comp_level;
        self
    }
    /// Programme reference level (dialogue level) in -31.75..0 dB, 0.25 dB steps, scaled x*2^16.
    /// Set `present=true` to embed.
    pub fn prog_ref_level(mut self, present: bool, level: i32) -> Self {
        self.inner.prog_ref_level_present = if present { 1 } else { 0 };
        self.inner.prog_ref_level = level;
        self
    }
    /// Downmix levels for PCE / ETSI ancData.
    pub fn pce_mixdown(mut self, present: bool, idx: u8) -> Self {
        self.inner.PCE_mixdown_idx_present = if present { 1 } else { 0 };
        // idx is not a separate field in this struct; kept for API symmetry – use `centerMixLevel` etc.
        let _ = idx;
        self
    }
    pub fn center_mix_level(mut self, level: i8) -> Self {
        self.inner.centerMixLevel = level;
        self
    }
    pub fn surround_mix_level(mut self, level: i8) -> Self {
        self.inner.surroundMixLevel = level;
        self
    }
    pub fn dolby_surround_mode(mut self, mode: u8) -> Self {
        self.inner.dolbySurroundMode = mode;
        self
    }
    pub fn drc_presentation_mode(mut self, mode: u8) -> Self {
        self.inner.drcPresentationMode = mode;
        self
    }
    pub fn ext_anc_data_enable(mut self, enable: bool) -> Self {
        self.inner.ExtMetaData.extAncDataEnable = if enable { 1 } else { 0 };
        self
    }
}

// ---------------------------------------------------------------------------
// Encoder
// ---------------------------------------------------------------------------
pub struct Encoder {
    handle: EncoderHandle,
}

#[derive(Debug, Clone, Copy)]
pub struct EncodeInfo {
    pub input_consumed: usize,
    pub output_size: usize,
    pub ancillary_consumed: usize,
    pub bit_reservoir_state: i32,
}

impl Encoder {
    /// Convenience: builder entry point.
    pub fn builder(params: EncoderParams) -> EncoderBuilder {
        EncoderBuilder::new(params)
    }

    pub fn new(params: EncoderParams) -> Result<Self, EncoderError> {
        Self::new_with_capacity(params, 0, None)
    }

    pub fn new_with_capacity(
        params: EncoderParams,
        max_modules: u32,
        max_channels: Option<u32>,
    ) -> Result<Self, EncoderError> {
        let ch_count = params.channels.channel_count() as u32;
        let alloc_channels = max_channels.unwrap_or(ch_count);
        // ensure alloc_channels >= ch_count; also allow 0 for "max available"
        let alloc = if alloc_channels == 0 {
            0
        } else {
            alloc_channels.max(ch_count)
        };
        let handle = EncoderHandle::alloc(max_modules as usize, alloc as usize)?;

        unsafe {
            let aot = params.audio_object_type.to_sys();
            check(sys::aacEncoder_SetParam(
                handle.ptr,
                sys::AACENC_PARAM_AACENC_AOT,
                aot as u32,
            ))?;

            let bitrate_mode = match params.bit_rate {
                BitRate::Cbr(bitrate) => {
                    check(sys::aacEncoder_SetParam(
                        handle.ptr,
                        sys::AACENC_PARAM_AACENC_BITRATE,
                        bitrate,
                    ))?;
                    0
                }
                BitRate::VbrVeryLow => 1,
                BitRate::VbrLow => 2,
                BitRate::VbrMedium => 3,
                BitRate::VbrHigh => 4,
                BitRate::VbrVeryHigh => 5,
            };
            check(sys::aacEncoder_SetParam(
                handle.ptr,
                sys::AACENC_PARAM_AACENC_BITRATEMODE,
                bitrate_mode,
            ))?;
            check(sys::aacEncoder_SetParam(
                handle.ptr,
                sys::AACENC_PARAM_AACENC_SAMPLERATE,
                params.sample_rate,
            ))?;
            check(sys::aacEncoder_SetParam(
                handle.ptr,
                sys::AACENC_PARAM_AACENC_TRANSMUX,
                params.transport.to_sys(),
            ))?;
            check(sys::aacEncoder_SetParam(
                handle.ptr,
                sys::AACENC_PARAM_AACENC_CHANNELMODE,
                params.channels.to_sys(),
            ))?;

            if let Some(v) = params.afterburner {
                check(sys::aacEncoder_SetParam(
                    handle.ptr,
                    sys::AACENC_PARAM_AACENC_AFTERBURNER,
                    if v { 1 } else { 0 },
                ))?;
            }
            if let Some(v) = params.sbr_mode {
                // expects signed: -1 auto, 0 off, 1 on
                check(sys::aacEncoder_SetParam(
                    handle.ptr,
                    sys::AACENC_PARAM_AACENC_SBR_MODE,
                    v as u32,
                ))?;
            }
            if let Some(v) = params.sbr_ratio {
                check(sys::aacEncoder_SetParam(
                    handle.ptr,
                    sys::AACENC_PARAM_AACENC_SBR_RATIO,
                    v,
                ))?;
            }
            if let Some(v) = params.granule_length {
                check(sys::aacEncoder_SetParam(
                    handle.ptr,
                    sys::AACENC_PARAM_AACENC_GRANULE_LENGTH,
                    v,
                ))?;
            }
            if let Some(v) = params.channel_order {
                check(sys::aacEncoder_SetParam(
                    handle.ptr,
                    sys::AACENC_PARAM_AACENC_CHANNELORDER,
                    v as u32,
                ))?;
            }
            if let Some(v) = params.bandwidth {
                check(sys::aacEncoder_SetParam(
                    handle.ptr,
                    sys::AACENC_PARAM_AACENC_BANDWIDTH,
                    v,
                ))?;
            }
            if let Some(v) = params.peak_bitrate {
                check(sys::aacEncoder_SetParam(
                    handle.ptr,
                    sys::AACENC_PARAM_AACENC_PEAK_BITRATE,
                    v,
                ))?;
            }
            if let Some(v) = params.signaling_mode {
                check(sys::aacEncoder_SetParam(
                    handle.ptr,
                    sys::AACENC_PARAM_AACENC_SIGNALING_MODE,
                    v as u32,
                ))?;
            }
            if let Some(v) = params.header_period {
                check(sys::aacEncoder_SetParam(
                    handle.ptr,
                    sys::AACENC_PARAM_AACENC_HEADER_PERIOD,
                    v,
                ))?;
            }
            if let Some(v) = params.tpsubframes {
                check(sys::aacEncoder_SetParam(
                    handle.ptr,
                    sys::AACENC_PARAM_AACENC_TPSUBFRAMES,
                    v,
                ))?;
            }
            if let Some(v) = params.audiomux_version {
                check(sys::aacEncoder_SetParam(
                    handle.ptr,
                    sys::AACENC_PARAM_AACENC_AUDIOMUXVER,
                    v,
                ))?;
            }
            if let Some(v) = params.protection {
                check(sys::aacEncoder_SetParam(
                    handle.ptr,
                    sys::AACENC_PARAM_AACENC_PROTECTION,
                    if v { 1 } else { 0 },
                ))?;
            }
            if let Some(v) = params.ancillary_bitrate {
                check(sys::aacEncoder_SetParam(
                    handle.ptr,
                    sys::AACENC_PARAM_AACENC_ANCILLARY_BITRATE,
                    v,
                ))?;
            }
            if let Some(v) = params.metadata_mode {
                check(sys::aacEncoder_SetParam(
                    handle.ptr,
                    sys::AACENC_PARAM_AACENC_METADATA_MODE,
                    v,
                ))?;
            }

            // initialize encoder – as per docs, call with null params triggers reconfiguration
            check(sys::aacEncEncode(
                handle.ptr,
                ptr::null(),
                ptr::null(),
                ptr::null(),
                ptr::null_mut(),
            ))?;
        }

        Ok(Encoder { handle })
    }

    /// Generic param setter for advanced usage. See `AACENC_PARAM` constants.
    pub fn set_param(&self, param: sys::AACENC_PARAM, value: u32) -> Result<(), EncoderError> {
        check(unsafe { sys::aacEncoder_SetParam(self.handle.ptr, param, value) })
    }

    pub fn get_param(&self, param: sys::AACENC_PARAM) -> u32 {
        unsafe { sys::aacEncoder_GetParam(self.handle.ptr, param) }
    }

    /// Control state for internal reconfiguration. See `AACENC_CTRLFLAGS`.
    pub fn set_control_state(&self, flags: u32) -> Result<(), EncoderError> {
        self.set_param(sys::AACENC_PARAM_AACENC_CONTROL_STATE, flags)
    }
    pub fn get_control_state(&self) -> u32 {
        self.get_param(sys::AACENC_PARAM_AACENC_CONTROL_STATE)
    }

    pub fn info(&self) -> Result<InfoStruct, EncoderError> {
        let mut info = MaybeUninit::uninit();
        check(unsafe { sys::aacEncInfo(self.handle.ptr, info.as_mut_ptr()) })?;
        Ok(unsafe { info.assume_init() })
    }

    /// Returns the AudioSpecificConfig / StreamMuxConfig as stored in `info.confBuf` (up to `confSize` bytes).
    pub fn conf(&self) -> Result<Vec<u8>, EncoderError> {
        let info = self.info()?;
        let size = info.confSize as usize;
        if size == 0 {
            return Ok(Vec::new());
        }
        let mut v = vec![0u8; size];
        unsafe {
            std::ptr::copy_nonoverlapping(info.confBuf.as_ptr(), v.as_mut_ptr(), size);
        }
        Ok(v)
    }

    pub fn encode(&self, input: &[i16], output: &mut [u8]) -> Result<EncodeInfo, EncoderError> {
        self.encode_ancillary(input, &[], output)
    }

    /// Encode with optional ancillary data. Pass empty slice if none.
    pub fn encode_ancillary(
        &self,
        input: &[i16],
        ancillary: &[u8],
        output: &mut [u8],
    ) -> Result<EncodeInfo, EncoderError> {
        let input_len = cmp::min(i32::MAX as usize, input.len()) as i32;
        let mut output_buf = output.as_mut_ptr() as *mut c_void;
        let mut output_buf_ident: c_int = sys::AACENC_BufferIdentifier_OUT_BITSTREAM_DATA as c_int;
        let mut output_buf_size: c_int = output.len() as c_int;
        let mut output_buf_el_size: c_int = mem::size_of::<u8>() as c_int;
        let output_desc = sys::AACENC_BufDesc {
            numBufs: 1,
            bufs: &mut output_buf as *mut _,
            bufferIdentifiers: &mut output_buf_ident as *mut c_int,
            bufSizes: &mut output_buf_size as *mut c_int,
            bufElSizes: &mut output_buf_el_size as *mut c_int,
        };

        let in_args = sys::AACENC_InArgs {
            numInSamples: input_len,
            numAncBytes: ancillary.len() as c_int,
        };
        let mut out_args = unsafe { mem::zeroed::<sys::AACENC_OutArgs>() };

        if ancillary.is_empty() {
            let input_buf = input.as_ptr() as *mut i16 as *mut c_void;
            let mut input_buf_ident: c_int = sys::AACENC_BufferIdentifier_IN_AUDIO_DATA as c_int;
            let mut input_buf_size: c_int = input_len;
            let mut input_buf_el_size: c_int = mem::size_of::<i16>() as c_int;
            let mut input_buf_ptr = input_buf;
            let input_desc = sys::AACENC_BufDesc {
                numBufs: 1,
                bufs: &mut input_buf_ptr as *mut _,
                bufferIdentifiers: &mut input_buf_ident as *mut c_int,
                bufSizes: &mut input_buf_size as *mut c_int,
                bufElSizes: &mut input_buf_el_size as *mut c_int,
            };
            let err = unsafe {
                sys::aacEncEncode(
                    self.handle.ptr,
                    &input_desc,
                    &output_desc,
                    &in_args,
                    &mut out_args,
                )
            };
            if err == sys::AACENC_ERROR_AACENC_ENCODE_EOF {
                return Err(EncoderError(err));
            }
            check(err)?;
        } else {
            let input_buf = input.as_ptr() as *mut i16 as *mut c_void;
            let anc_ptr = ancillary.as_ptr() as *mut u8 as *mut c_void;
            let input_buf_ident: c_int = sys::AACENC_BufferIdentifier_IN_AUDIO_DATA as c_int;
            let anc_ident: c_int = sys::AACENC_BufferIdentifier_IN_ANCILLRY_DATA as c_int;
            let input_buf_size: c_int = input_len;
            let anc_size: c_int = ancillary.len() as c_int;
            let input_buf_el_size: c_int = mem::size_of::<i16>() as c_int;
            let anc_el_size: c_int = mem::size_of::<u8>() as c_int;
            let mut bufs: [*mut c_void; 2] = [input_buf, anc_ptr];
            let mut ids: [c_int; 2] = [input_buf_ident, anc_ident];
            let mut sizes: [c_int; 2] = [input_buf_size, anc_size];
            let mut el_sizes: [c_int; 2] = [input_buf_el_size, anc_el_size];
            let input_desc = sys::AACENC_BufDesc {
                numBufs: 2,
                bufs: bufs.as_mut_ptr(),
                bufferIdentifiers: ids.as_mut_ptr(),
                bufSizes: sizes.as_mut_ptr(),
                bufElSizes: el_sizes.as_mut_ptr(),
            };
            let err = unsafe {
                sys::aacEncEncode(
                    self.handle.ptr,
                    &input_desc,
                    &output_desc,
                    &in_args,
                    &mut out_args,
                )
            };
            if err == sys::AACENC_ERROR_AACENC_ENCODE_EOF {
                return Err(EncoderError(err));
            }
            check(err)?;
        }
        Ok(EncodeInfo {
            input_consumed: out_args.numInSamples as usize,
            output_size: out_args.numOutBytes as usize,
            ancillary_consumed: out_args.numAncBytes as usize,
            bit_reservoir_state: out_args.bitResState,
        })
    }
    // encode_inner removed – logic inlined in encode_ancillary

    /// Trigger encoder (re)configuration without encoding. Mirrors `aacEncEncode(h, NULL,NULL,NULL,NULL)`.
    /// Use after changing params via `set_param` if you want explicit control instead of implicit reconfigure on next `encode`.
    pub fn reconfigure(&self) -> Result<(), EncoderError> {
        check(unsafe {
            sys::aacEncEncode(
                self.handle.ptr,
                ptr::null(),
                ptr::null(),
                ptr::null(),
                ptr::null_mut(),
            )
        })
    }

    /// Encode with metadata (e.g. DRC). Pass `metadata` as defined in `AACENC_MetaData` docs.
    /// This uses `IN_AUDIO_DATA` + `IN_METADATA_SETUP` buffers.
    pub fn encode_with_metadata(
        &self,
        input: &[i16],
        metadata: &sys::AACENC_MetaData,
        output: &mut [u8],
    ) -> Result<EncodeInfo, EncoderError> {
        self.encode_with_ancillary_and_metadata(input, &[], Some(metadata), output)
    }

    /// Encode with optional ancillary and optional metadata.
    ///- `ancillary`: embed ancillary bytes (empty if none)
    ///- `metadata`: `Some(&AACENC_MetaData)` to embed DRC etc., `None` for no metadata
    pub fn encode_with_ancillary_and_metadata(
        &self,
        input: &[i16],
        ancillary: &[u8],
        metadata: Option<&sys::AACENC_MetaData>,
        output: &mut [u8],
    ) -> Result<EncodeInfo, EncoderError> {
        if metadata.is_none() {
            return self.encode_ancillary(input, ancillary, output);
        }
        let metadata = metadata.unwrap();
        let input_len = cmp::min(i32::MAX as usize, input.len()) as i32;
        let mut output_buf = output.as_mut_ptr() as *mut c_void;
        let mut output_buf_ident: c_int = sys::AACENC_BufferIdentifier_OUT_BITSTREAM_DATA as c_int;
        let mut output_buf_size: c_int = output.len() as c_int;
        let mut output_buf_el_size: c_int = mem::size_of::<u8>() as c_int;
        let output_desc = sys::AACENC_BufDesc {
            numBufs: 1,
            bufs: &mut output_buf as *mut _,
            bufferIdentifiers: &mut output_buf_ident as *mut c_int,
            bufSizes: &mut output_buf_size as *mut c_int,
            bufElSizes: &mut output_buf_el_size as *mut c_int,
        };
        let in_args = sys::AACENC_InArgs {
            numInSamples: input_len,
            numAncBytes: ancillary.len() as c_int,
        };
        let mut out_args = unsafe { mem::zeroed::<sys::AACENC_OutArgs>() };
        // Build input descriptor with 2 or 3 buffers: audio, ancillary (optional), metadata
        let input_buf = input.as_ptr() as *mut i16 as *mut c_void;
        let mut bufs: [*mut c_void; 3] = [ptr::null_mut(); 3];
        let mut ids: [c_int; 3] = [0; 3];
        let mut sizes: [c_int; 3] = [0; 3];
        let mut el_sizes: [c_int; 3] = [0; 3];
        let mut n = 0usize;
        bufs[n] = input_buf;
        ids[n] = sys::AACENC_BufferIdentifier_IN_AUDIO_DATA as c_int;
        sizes[n] = input_len;
        el_sizes[n] = mem::size_of::<i16>() as c_int;
        n += 1;
        if !ancillary.is_empty() {
            bufs[n] = ancillary.as_ptr() as *mut u8 as *mut c_void;
            ids[n] = sys::AACENC_BufferIdentifier_IN_ANCILLRY_DATA as c_int;
            sizes[n] = ancillary.len() as c_int;
            el_sizes[n] = mem::size_of::<u8>() as c_int;
            n += 1;
        }
        bufs[n] = metadata as *const _ as *mut c_void;
        ids[n] = sys::AACENC_BufferIdentifier_IN_METADATA_SETUP as c_int;
        sizes[n] = mem::size_of::<sys::AACENC_MetaData>() as c_int;
        el_sizes[n] = mem::size_of::<u8>() as c_int;
        n += 1;
        let input_desc = sys::AACENC_BufDesc {
            numBufs: n as c_int,
            bufs: bufs.as_mut_ptr(),
            bufferIdentifiers: ids.as_mut_ptr(),
            bufSizes: sizes.as_mut_ptr(),
            bufElSizes: el_sizes.as_mut_ptr(),
        };
        let err = unsafe {
            sys::aacEncEncode(
                self.handle.ptr,
                &input_desc,
                &output_desc,
                &in_args,
                &mut out_args,
            )
        };
        if err == sys::AACENC_ERROR_AACENC_ENCODE_EOF {
            return Err(EncoderError(err));
        }
        check(err)?;
        Ok(EncodeInfo {
            input_consumed: out_args.numInSamples as usize,
            output_size: out_args.numOutBytes as usize,
            ancillary_consumed: out_args.numAncBytes as usize,
            bit_reservoir_state: out_args.bitResState,
        })
    }

    /// Superframing variant for DAB+/DRM+ etc. Uses `OUT_AU_SIZES` to return per-AU sizes.
    /// Set `EncoderParams::tpsubframes` >1 and `transport` to appropriate LATM/LOAS/ADTS first.
    /// `au_sizes` must have capacity >= tpsubframes (e.g. 4 for ADTS, 2 for LOAS/LATM); element size is `i32`.
    /// On success, `au_sizes` is filled with the size in bytes of each AU and `EncodeInfo::output_size` is total.
    /// Ancillary/metadata can be empty; for combined use, call `encode_superframe_with_ancillary_and_metadata`.
    pub fn encode_superframe(
        &self,
        input: &[i16],
        output: &mut [u8],
        au_sizes: &mut [i32],
    ) -> Result<EncodeInfo, EncoderError> {
        self.encode_superframe_with_ancillary(input, &[], output, au_sizes)
    }

    /// Superframing with ancillary data.
    pub fn encode_superframe_with_ancillary(
        &self,
        input: &[i16],
        ancillary: &[u8],
        output: &mut [u8],
        au_sizes: &mut [i32],
    ) -> Result<EncodeInfo, EncoderError> {
        self.encode_superframe_with_ancillary_and_metadata(input, ancillary, None, output, au_sizes)
    }

    /// Superframing with ancillary and optional metadata.
    pub fn encode_superframe_with_ancillary_and_metadata(
        &self,
        input: &[i16],
        ancillary: &[u8],
        metadata: Option<&sys::AACENC_MetaData>,
        output: &mut [u8],
        au_sizes: &mut [i32],
    ) -> Result<EncodeInfo, EncoderError> {
        let input_len = cmp::min(i32::MAX as usize, input.len()) as i32;
        // output buffers: bitstream + AU sizes
        let mut output_buf = output.as_mut_ptr() as *mut c_void;
        let mut au_buf = au_sizes.as_mut_ptr() as *mut c_void;
        let mut output_buf_ident: c_int = sys::AACENC_BufferIdentifier_OUT_BITSTREAM_DATA as c_int;
        let mut au_ident: c_int = sys::AACENC_BufferIdentifier_OUT_AU_SIZES as c_int;
        let mut output_buf_size: c_int = output.len() as c_int;
        let mut au_size_bytes: c_int = (au_sizes.len() * mem::size_of::<i32>()) as c_int;
        let mut output_buf_el_size: c_int = mem::size_of::<u8>() as c_int;
        let mut au_el_size: c_int = mem::size_of::<i32>() as c_int;
        let mut out_bufs: [*mut c_void; 2] = [output_buf, au_buf];
        let mut out_ids: [c_int; 2] = [output_buf_ident, au_ident];
        let mut out_sizes: [c_int; 2] = [output_buf_size, au_size_bytes];
        let mut out_el_sizes: [c_int; 2] = [output_buf_el_size, au_el_size];
        let output_desc = sys::AACENC_BufDesc {
            numBufs: 2,
            bufs: out_bufs.as_mut_ptr(),
            bufferIdentifiers: out_ids.as_mut_ptr(),
            bufSizes: out_sizes.as_mut_ptr(),
            bufElSizes: out_el_sizes.as_mut_ptr(),
        };
        let in_args = sys::AACENC_InArgs {
            numInSamples: input_len,
            numAncBytes: ancillary.len() as c_int,
        };
        let mut out_args = unsafe { mem::zeroed::<sys::AACENC_OutArgs>() };
        // Build input descriptor: audio (+ ancillary) (+ metadata)
        let input_buf = input.as_ptr() as *mut i16 as *mut c_void;
        let mut in_bufs: [*mut c_void; 3] = [ptr::null_mut(); 3];
        let mut in_ids: [c_int; 3] = [0; 3];
        let mut in_sizes: [c_int; 3] = [0; 3];
        let mut in_el_sizes: [c_int; 3] = [0; 3];
        let mut n = 0usize;
        in_bufs[n] = input_buf;
        in_ids[n] = sys::AACENC_BufferIdentifier_IN_AUDIO_DATA as c_int;
        in_sizes[n] = input_len;
        in_el_sizes[n] = mem::size_of::<i16>() as c_int;
        n += 1;
        if !ancillary.is_empty() {
            in_bufs[n] = ancillary.as_ptr() as *mut u8 as *mut c_void;
            in_ids[n] = sys::AACENC_BufferIdentifier_IN_ANCILLRY_DATA as c_int;
            in_sizes[n] = ancillary.len() as c_int;
            in_el_sizes[n] = mem::size_of::<u8>() as c_int;
            n += 1;
        }
        if let Some(meta) = metadata {
            in_bufs[n] = meta as *const _ as *mut c_void;
            in_ids[n] = sys::AACENC_BufferIdentifier_IN_METADATA_SETUP as c_int;
            in_sizes[n] = mem::size_of::<sys::AACENC_MetaData>() as c_int;
            in_el_sizes[n] = mem::size_of::<u8>() as c_int;
            n += 1;
        }
        let input_desc = sys::AACENC_BufDesc {
            numBufs: n as c_int,
            bufs: in_bufs.as_mut_ptr(),
            bufferIdentifiers: in_ids.as_mut_ptr(),
            bufSizes: in_sizes.as_mut_ptr(),
            bufElSizes: in_el_sizes.as_mut_ptr(),
        };
        let err = unsafe {
            sys::aacEncEncode(
                self.handle.ptr,
                &input_desc,
                &output_desc,
                &in_args,
                &mut out_args,
            )
        };
        if err == sys::AACENC_ERROR_AACENC_ENCODE_EOF {
            return Err(EncoderError(err));
        }
        check(err)?;
        Ok(EncodeInfo {
            input_consumed: out_args.numInSamples as usize,
            output_size: out_args.numOutBytes as usize,
            ancillary_consumed: out_args.numAncBytes as usize,
            bit_reservoir_state: out_args.bitResState,
        })
    }

    /// Flush encoder – call after feeding all input. Returns Some(EncodeInfo) while
    /// delayed frames remain, None when EOF reached.
    pub fn flush(&self, output: &mut [u8]) -> Result<Option<EncodeInfo>, EncoderError> {
        let mut output_buf = output.as_mut_ptr() as *mut c_void;
        let mut output_buf_ident: c_int = sys::AACENC_BufferIdentifier_OUT_BITSTREAM_DATA as c_int;
        let mut output_buf_size: c_int = output.len() as c_int;
        let mut output_buf_el_size: c_int = mem::size_of::<u8>() as c_int;
        let output_desc = sys::AACENC_BufDesc {
            numBufs: 1,
            bufs: &mut output_buf as *mut _,
            bufferIdentifiers: &mut output_buf_ident as *mut c_int,
            bufSizes: &mut output_buf_size as *mut c_int,
            bufElSizes: &mut output_buf_el_size as *mut c_int,
        };
        let in_args = sys::AACENC_InArgs {
            numInSamples: -1,
            numAncBytes: 0,
        };
        let mut out_args = unsafe { mem::zeroed::<sys::AACENC_OutArgs>() };
        // For flush, input descriptor can be null as per re-init pattern; try null first
        let mut err = unsafe {
            sys::aacEncEncode(
                self.handle.ptr,
                ptr::null(),
                &output_desc,
                &in_args,
                &mut out_args,
            )
        };
        if err == sys::AACENC_ERROR_AACENC_UNSUPPORTED_PARAMETER {
            // fallback: provide empty descriptor with numBufs=0
            let mut empty_ptr: *mut c_void = ptr::null_mut();
            let mut empty_id: c_int = sys::AACENC_BufferIdentifier_IN_AUDIO_DATA as c_int;
            let mut empty_size: c_int = 0;
            let mut empty_el: c_int = 0;
            let empty_desc = sys::AACENC_BufDesc {
                numBufs: 0,
                bufs: &mut empty_ptr as *mut _,
                bufferIdentifiers: &mut empty_id as *mut _,
                bufSizes: &mut empty_size as *mut _,
                bufElSizes: &mut empty_el as *mut _,
            };
            err = unsafe {
                sys::aacEncEncode(
                    self.handle.ptr,
                    &empty_desc,
                    &output_desc,
                    &in_args,
                    &mut out_args,
                )
            };
        }
        if err == sys::AACENC_ERROR_AACENC_ENCODE_EOF {
            return Ok(None);
        }
        check(err)?;
        if out_args.numOutBytes == 0 {
            return Ok(None);
        }
        Ok(Some(EncodeInfo {
            input_consumed: out_args.numInSamples as usize,
            output_size: out_args.numOutBytes as usize,
            ancillary_consumed: out_args.numAncBytes as usize,
            bit_reservoir_state: out_args.bitResState,
        }))
    }

    /// Convenience: drain remaining delayed frames into Vec<u8>
    pub fn drain_flush(&self, max_frame_bytes: usize) -> Result<Vec<u8>, EncoderError> {
        let mut out = Vec::new();
        let mut buf = vec![0u8; max_frame_bytes.max(8192)];
        while let Some(info) = self.flush(&mut buf)? {
            out.extend_from_slice(&buf[..info.output_size]);
        }
        Ok(out)
    }
}

impl Debug for Encoder {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Encoder {{ handle: {:?} }}", self.handle.ptr)
    }
}

/// Retrieve library info (version).
pub fn get_lib_info() -> Result<LibInfo, EncoderError> {
    let mut info = MaybeUninit::<LibInfo>::uninit();
    let err = unsafe { sys::aacEncGetLibInfo(info.as_mut_ptr()) };
    check(err)?;
    Ok(unsafe { info.assume_init() })
}
