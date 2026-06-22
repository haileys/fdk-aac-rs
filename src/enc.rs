use std::cmp;
use std::fmt::{self, Display, Debug};
use std::mem::{self, MaybeUninit};
use std::os::raw::{c_void, c_uint, c_int};
use std::ptr;

use fdk_aac_sys as sys;

pub use sys::AACENC_InfoStruct as InfoStruct;

pub struct EncoderError(sys::AACENC_ERROR);

impl EncoderError {
    fn message(&self) -> &'static str {
        match self.0 {
            sys::AACENC_ERROR_AACENC_OK => "Ok",
            sys::AACENC_ERROR_AACENC_INVALID_HANDLE => "Handle passed to function call was invalid.",
            sys::AACENC_ERROR_AACENC_MEMORY_ERROR => "Memory allocation failed.",
            sys::AACENC_ERROR_AACENC_UNSUPPORTED_PARAMETER => "Parameter not available.",
            sys::AACENC_ERROR_AACENC_INVALID_CONFIG => "Configuration not provided.",
            sys::AACENC_ERROR_AACENC_INIT_ERROR => "General initialization error.",
            sys::AACENC_ERROR_AACENC_INIT_AAC_ERROR => "AAC library initialization error.",
            sys::AACENC_ERROR_AACENC_INIT_SBR_ERROR => "SBR library initialization error.",
            sys::AACENC_ERROR_AACENC_INIT_TP_ERROR => "Transport library initialization error.",
            sys::AACENC_ERROR_AACENC_INIT_META_ERROR => "Meta data library initialization error.",
            sys::AACENC_ERROR_AACENC_INIT_MPS_ERROR => "MPS library initialization error.",
            sys::AACENC_ERROR_AACENC_ENCODE_ERROR => "The encoding process was interrupted by an unexpected error.",
            sys::AACENC_ERROR_AACENC_ENCODE_EOF => "End of file reached.",
            _ => "Unknown error",
        }
    }
}

impl Debug for EncoderError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "EncoderError {{ code: {:?}, message: {:?} }}", self.0 as c_int, self.message())
    }
}

impl Display for EncoderError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.message())
    }
}

fn check(e: sys::AACENC_ERROR) -> Result<(), EncoderError> {
    if e == sys::AACENC_ERROR_AACENC_OK {
        Ok(())
    } else {
        Err(EncoderError(e))
    }
}

struct EncoderHandle {
    ptr: sys::HANDLE_AACENCODER,
}

unsafe impl Send for EncoderHandle {}
unsafe impl Sync for EncoderHandle {}

impl EncoderHandle {
    pub fn alloc(max_modules: usize, max_channels: usize) -> Result<Self, EncoderError> {
        let mut ptr: sys::HANDLE_AACENCODER = ptr::null_mut();
        check(unsafe {
            sys::aacEncOpen(&mut ptr as *mut _, max_modules as c_uint, max_channels as c_uint)
        })?;
        Ok(EncoderHandle { ptr })
    }
}

impl Drop for EncoderHandle {
    fn drop(&mut self) {
        unsafe { sys::aacEncClose(&mut self.ptr as *mut _); }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum BitRate {
    Cbr(u32),
    VbrVeryLow,
    VbrLow,
    VbrMedium,
    VbrHigh,
    VbrVeryHigh,
}

#[derive(Debug, Clone, Copy)]
pub enum ChannelMode {
    Mono,
    Stereo,
}

#[derive(Debug, Clone, Copy)]
pub enum AudioObjectType {
    /// MPEG-4 AAC Low Complexity.
    ///
    /// Value: 2
    Mpeg4LowComplexity,
    /// MPEG-4 AAC Low Complexity with Spectral Band Replication (HE-AAC).
    ///
    /// Value: 5
    Mpeg4HeAac,
    /// MPEG-4 AAC Low Complexity with Spectral Band Replication and Parametric
    /// Stereo (HE-AAC v2). This configuration can be used only with stereo
    /// input audio data.
    ///
    /// Value: 29
    Mpeg4HeAacV2,
    /// MPEG-4 AAC Low-Delay.
    ///
    /// Value: 23
    Mpeg4LowDelay,
    /// MPEG-4 AAC Enhanced Low-Delay.
    ///
    /// Value: 39
    Mpeg4EnhancedLowDelay,
    /// MPEG-2 AAC Low Complexity.
    ///
    /// Value: 129
    Mpeg2Aac,
    /// MPEG-2 AAC Low Complexity with Spectral Band Replication (HE-AAC)
    ///
    /// Value: 132
    Mpeg2HeAac,
}

pub struct EncoderParams {
    pub bit_rate: BitRate,
    pub sample_rate: u32,
    pub transport: Transport,
    pub channels: ChannelMode,
    pub audio_object_type: AudioObjectType,
}

pub struct Encoder {
    handle: EncoderHandle,
}

#[derive(Debug)]
pub enum Transport {
    Adts,
    Raw,
}

#[derive(Debug)]
pub struct EncodeInfo {
    pub input_consumed: usize,
    pub output_size: usize,
}

impl Encoder {
    pub fn new(params: EncoderParams) -> Result<Self, EncoderError> {
        let handle = EncoderHandle::alloc(0, 2 /* hardcode stereo */)?;

        unsafe {
            let aot = match params.audio_object_type {
                AudioObjectType::Mpeg4LowComplexity => sys::AUDIO_OBJECT_TYPE_AOT_AAC_LC,
                AudioObjectType::Mpeg4HeAac => sys::AUDIO_OBJECT_TYPE_AOT_SBR,
                AudioObjectType::Mpeg4HeAacV2 => sys::AUDIO_OBJECT_TYPE_AOT_PS,
                AudioObjectType::Mpeg4LowDelay => sys::AUDIO_OBJECT_TYPE_AOT_ER_AAC_LD,
                AudioObjectType::Mpeg4EnhancedLowDelay => sys::AUDIO_OBJECT_TYPE_AOT_ER_AAC_ELD,
                AudioObjectType::Mpeg2Aac => sys::AUDIO_OBJECT_TYPE_AOT_MP2_AAC_LC,
                AudioObjectType::Mpeg2HeAac => sys::AUDIO_OBJECT_TYPE_AOT_MP2_SBR,
            };

            check(sys::aacEncoder_SetParam(handle.ptr, sys::AACENC_PARAM_AACENC_AOT, aot as u32))?;

            let bitrate_mode = match params.bit_rate {
                BitRate::Cbr(bitrate) => {
                    check(sys::aacEncoder_SetParam(handle.ptr, sys::AACENC_PARAM_AACENC_BITRATE, bitrate))?;
                    0
                }
                BitRate::VbrVeryLow => 1,
                BitRate::VbrLow => 2,
                BitRate::VbrMedium => 3,
                BitRate::VbrHigh => 4,
                BitRate::VbrVeryHigh => 5,
            };

            check(sys::aacEncoder_SetParam(handle.ptr, sys::AACENC_PARAM_AACENC_BITRATEMODE, bitrate_mode))?;

            check(sys::aacEncoder_SetParam(handle.ptr, sys::AACENC_PARAM_AACENC_SAMPLERATE, params.sample_rate))?;

            check(sys::aacEncoder_SetParam(handle.ptr, sys::AACENC_PARAM_AACENC_TRANSMUX, match params.transport {
                Transport::Adts => 2,
                Transport::Raw => 0,
            }))?;

            // hardcode SBR off for now
            check(sys::aacEncoder_SetParam(handle.ptr, sys::AACENC_PARAM_AACENC_SBR_MODE, 0))?;

            check(sys::aacEncoder_SetParam(
                handle.ptr,
                sys::AACENC_PARAM_AACENC_CHANNELMODE,
                match params.channels {
                    ChannelMode::Mono => 1,
                    ChannelMode::Stereo => 2,
                },
            ))?;

            // call encode once with all null params according to docs
            check(sys::aacEncEncode(handle.ptr, ptr::null(), ptr::null(), ptr::null(), ptr::null_mut()))?;
        }

        Ok(Encoder { handle })
    }

    pub fn info(&self) -> Result<InfoStruct, EncoderError> {
        let mut info = MaybeUninit::uninit();
        check(unsafe { sys::aacEncInfo(self.handle.ptr, info.as_mut_ptr()) })?;
        Ok(unsafe { info.assume_init() })
    }

    /// Encode interleaved PCM into the output buffer. Returns the number of
    /// output bytes produced and input samples consumed.
    pub fn encode(&self, input: &[i16], output: &mut [u8]) -> Result<EncodeInfo, EncoderError> {
        let num_in_samples = cmp::min(i32::MAX as usize, input.len()) as c_int;
        self.encode_inner(input, num_in_samples, output)
    }

    /// Flush the encoder's internal delay lines at end-of-stream.
    ///
    /// libfdk-aac buffers ~1-2 frames internally, so after the final
    /// [`encode`](Self::encode) those frames are still pending. Call `flush`
    /// repeatedly — writing `output[..output_size]` after each call — until the
    /// returned `output_size` is `0`, which means the encoder is fully drained
    /// (libfdk-aac reports `AACENC_ENCODE_EOF`). Not calling this truncates the
    /// tail of the stream by the encoder delay (~43 ms at 48 kHz for AAC-LC).
    ///
    /// ```no_run
    /// # use fdk_aac::enc::Encoder;
    /// # fn run(encoder: &Encoder, out: &mut [u8]) -> Result<(), fdk_aac::enc::EncoderError> {
    /// loop {
    ///     let info = encoder.flush(out)?;
    ///     if info.output_size == 0 { break; }
    ///     // write out[..info.output_size]
    /// }
    /// # Ok(()) }
    /// ```
    pub fn flush(&self, output: &mut [u8]) -> Result<EncodeInfo, EncoderError> {
        // Empty input buffer + numInSamples = -1 is the documented flush signal.
        self.encode_inner(&[], -1, output)
    }

    /// Encoder priming delay in PCM samples per channel, excluding SBR
    /// (`nDelayCore`). This is the value to use when writing an MP4 edit list
    /// for gapless playback. The SBR-inclusive `nDelay` is available via
    /// [`info`](Self::info).
    pub fn delay(&self) -> Result<u32, EncoderError> {
        Ok(self.info()?.nDelayCore)
    }

    fn encode_inner(&self, input: &[i16], num_in_samples: c_int, output: &mut [u8]) -> Result<EncodeInfo, EncoderError> {
        let mut input_buf = input.as_ptr() as *mut i16;
        let mut input_buf_ident: c_int = sys::AACENC_BufferIdentifier_IN_AUDIO_DATA as c_int;
        // Buffer size is the real slice length (0 on flush); the control value
        // numInSamples is passed separately (-1 on flush).
        let mut input_buf_size: c_int = cmp::min(i32::MAX as usize, input.len()) as c_int;
        let mut input_buf_el_size: c_int = mem::size_of::<i16>() as c_int;
        let input_desc = sys::AACENC_BufDesc {
            numBufs: 1,
            bufs: &mut input_buf as *mut _ as *mut *mut c_void,
            bufferIdentifiers: &mut input_buf_ident as *mut c_int,
            bufSizes: &mut input_buf_size as *mut c_int,
            bufElSizes: &mut input_buf_el_size as *mut c_int,
        };

        let mut output_buf = output.as_mut_ptr();
        let mut output_buf_ident: c_int = sys::AACENC_BufferIdentifier_OUT_BITSTREAM_DATA as c_int;
        let mut output_buf_size: c_int = output.len() as c_int;
        let mut output_buf_el_size: c_int = mem::size_of::<u8>() as c_int;
        let output_desc = sys::AACENC_BufDesc {
            numBufs: 1,
            bufs: &mut output_buf as *mut _ as *mut *mut c_void,
            bufferIdentifiers: &mut output_buf_ident as *mut _,
            bufSizes: &mut output_buf_size as *mut _,
            bufElSizes: &mut output_buf_el_size as *mut _,
        };

        let in_args = sys::AACENC_InArgs {
            numInSamples: num_in_samples,
            numAncBytes: 0,
        };

        let mut out_args = unsafe { mem::zeroed() };

        // AACENC_ENCODE_EOF marks a fully concluded flush — a successful terminal state, not a failure.
        let err = unsafe { sys::aacEncEncode(self.handle.ptr, &input_desc, &output_desc, &in_args, &mut out_args) };
        if err != sys::AACENC_ERROR_AACENC_OK && err != sys::AACENC_ERROR_AACENC_ENCODE_EOF {
            return Err(EncoderError(err));
        }

        Ok(EncodeInfo {
            output_size: out_args.numOutBytes as usize,
            input_consumed: out_args.numInSamples as usize,
        })
    }
}

impl Debug for Encoder {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Encoder {{ handle: {:?} }}", self.handle.ptr)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_encoder() -> Encoder {
        Encoder::new(EncoderParams {
            bit_rate: BitRate::Cbr(192_000),
            sample_rate: 48_000,
            transport: Transport::Adts,
            channels: ChannelMode::Stereo,
            audio_object_type: AudioObjectType::Mpeg4LowComplexity,
        }).expect("encoder init")
    }

    #[test]
    fn flush_recovers_buffered_frames() {
        let enc = make_encoder();
        let info = enc.info().unwrap();
        let per_frame_total = info.frameLength as usize * 2; // interleaved stereo
        let mut out = vec![0u8; info.maxOutBufBytes as usize];

        // A few full frames of a simple tone (exact multiple of frameLength).
        let input_frames = 10usize;
        let pcm: Vec<i16> = (0..per_frame_total * input_frames)
            .map(|i| (((i / 2) as f64 * 0.05).sin() * 8000.0) as i16)
            .collect();

        // Drive encode frame-by-frame; some frames stay buffered (the delay).
        let mut frames_from_encode = 0;
        for chunk in pcm.chunks(per_frame_total) {
            let i = enc.encode(chunk, &mut out).unwrap();
            if i.output_size > 0 {
                frames_from_encode += 1;
            }
        }

        // Drain. Bounded loop so a regression (flush always emits) can't hang.
        let mut frames_from_flush = 0;
        let mut drained = false;
        for _ in 0..32 {
            let i = enc.flush(&mut out).unwrap();
            if i.output_size == 0 {
                drained = true;
                break;
            }
            frames_from_flush += 1;
        }

        // The fix: before it, flush emitted 0 frames and the tail was lost.
        assert!(frames_from_flush >= 1, "flush must recover buffered frames");
        // The flush loop terminates (encoder reports it is fully drained).
        assert!(drained, "flush did not terminate within the bounded loop");
        // No net truncation: total emitted frames cover the whole input. The
        // encoder emits input + priming-delay frames, so total >= input_frames.
        assert!(
            frames_from_encode + frames_from_flush >= input_frames,
            "encoded + flushed frames must cover the input"
        );
    }

    #[test]
    fn delay_is_nonzero() {
        let enc = make_encoder();
        assert!(enc.delay().unwrap() > 0, "AAC-LC has a non-zero priming delay");
    }
}
