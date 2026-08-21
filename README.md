# fdk-aac [![docs](https://docs.rs/fdk-aac/badge.svg)](https://docs.rs/fdk-aac)

Rust bindings for libfdk-aac (Fraunhofer FDK AAC Codec), covering AAC-LC / HE-AAC / HE-AACv2 / AAC-LD / AAC-ELD encoding and decoding.

Ported and expanded from [haileys/fdk-aac-rs](https://github.com/haileys/fdk-aac-rs) with full parity to the C++ reference `fdk-aac` library (`libAACenc` / `libAACdec`).

## Features vs C++ reference

All major `aacenc_lib.h` / `aacdecoder_lib.h` / `FDK_audio.h` APIs are now exposed, including niche DRM/DAB+ use-cases:

### Encoder (`fdk_aac::enc`)
- Full `CHANNEL_MODE` support: mono, stereo, 3ch, 4ch, 5ch, 5.1, 6.1, 7.1 (back/top_front/rear_surround/front_center), ELDv2 212
- Full `TRANSPORT_TYPE` support: Raw, ADIF, ADTS, LATM (MCP1/MCP0), LOAS, DRM + `Unknown` + `is_packet()` (`TT_IS_PACKET`)
- `AudioObjectType` full coverage: LC, HE-AAC, HE-AACv2, LD, ELD, MPEG-2 variants plus special-purpose `AacMain`/`AacSsr`/`AacLtp`/`TwinVq`/`Celp`/`Hvxc`/`ErAacLc`/`ErBsac`/`Usac`(42)/`Saoc`(43)/`LdMpegs`(44)/`Sls`/`DrmAac`/`DrmSbr`/`DrmMpegPs`/`DrmSurround`/`DrmUsac` + `Other(i32)` fallback; helpers `is_usac`/`is_lowdelay`/`can_do_ps` mirror `IS_USAC`/`IS_LOWDELAY`/`CAN_DO_PS`
- Bitrate control: CBR + 5 VBR modes, `peak_bitrate`
- Advanced params: `afterburner`, `sbr_mode`/`sbr_ratio`, `granule_length`, `channel_order` (MPEG/WAV), `bandwidth`, `signaling_mode`, `header_period`, `tpsubframes`, `audiomux_version`, `protection` (ADTS CRC), `ancillary_bitrate`, `metadata_mode`
- Generic `set_param` / `get_param` (any `AACENC_PARAM`), `set_control_state` / `get_control_state` (`AACENC_CONTROL_STATE`), `conf()` extraction, `get_lib_info()`, `reconfigure()` (NULL encode)
- Encode variants: `encode`, `encode_ancillary`, `encode_with_metadata`, `encode_with_ancillary_and_metadata`, **superframing** `encode_superframe`/`encode_superframe_with_ancillary`/`encode_superframe_with_ancillary_and_metadata` (uses `OUT_AU_SIZES` for DAB+ superframes, respects `tpsubframes`), flush/EOF handling (`flush`, `drain_flush`)
- Builder API: `Encoder::builder(params).afterburner(true).sbr_mode(1).tpsubframes(1).build()` covers all optional params
- **Metadata builder** `Metadata::new().drc_profiles(..).target_ref_levels(..).prog_ref_level(..).center_mix_level(..).ext_anc_data_enable(..)` wraps `AACENC_MetaData` safely for `encode_with_metadata`
- Dynamic handle allocation based on channel count (no longer hard-coded stereo)

### Decoder (`fdk_aac::dec`)
- Full `TRANSPORT_TYPE` support: Raw, ADIF, ADTS, LATM, LOAS, DRM + multi-layer `with_layers` / `try_new` + `is_packet()` (`TT_IS_PACKET`)
- Generic `set_param` for all `AACDEC_PARAM`: dual-channel mode, channel mapping, limiter, concealment, DRC (boost/attenuation/reference/heavy, `drc_default_presentation_mode`, `drc_enc_target_level`, `unidrc_*`), QMF low-power, metadata profile/expiry, `clear_buffer`, etc.
- Flags for `aacDecoder_DecodeFrame`: `DEC_CONCEAL`, `DEC_FLUSH`, `DEC_INTR`, `DEC_CLRHIST` + helpers `conceal_frame`, `flush_frame`, `decode_frame_with_intr`, `decode_frame_clear_hist`
- Ancillary data: `anc_data_init` / `anc_data_get`, `get_free_bytes`, `raw_isobmff_data`
- `config_raw` for single ASC and `config_raw_multi` / `fill_multi` for multi-layer streams
- `stream_info` (`CStreamInfo` incl. `outputLoudness`, `pChannelType`/`pChannelIndices` via `channel_types()`/`channel_indices()` **and typed** `channel_types_typed() -> Vec<AudioChannelType>`), `decoded_frame_size`, `is_valid`, explicit `close()`
- `DecoderError` helpers: `is_output_valid`, `is_init_error`, `is_decode_error`, `is_sync_error`, `is_anc_error` (mirrors `IS_*` macros) + sentinel-aware `message()`
- **FDK audio enums** ported: `AudioChannelType` (ACT_*, bitfield 0x00..0x23 with `from_sys`/`to_sys`), `FileFormat` (FF_*), `SbrSignaling` (SIG_*), plus `get_lib_info()`

```sh-session
$ git submodule update --init   # pulls fdk-aac sources into fdk-aac-sys/aac
$ cargo build
```

Requires a C++ compiler (`cc` crate uses `cc::Build`).

## Quick start

```rust,no_run
use fdk_aac::enc::{Encoder, EncoderParams, BitRate, ChannelMode, Transport, AudioObjectType};

let params = EncoderParams::new(
    BitRate::Cbr(64000),
    44100,
    Transport::Adts,
    ChannelMode::Stereo,
    AudioObjectType::Mpeg4LowComplexity,
);
let encoder = Encoder::new(params).unwrap();
let info = encoder.info().unwrap();
println!("frameLength={} delay={}", info.frameLength, info.nDelay);

let pcm = vec![0i16; info.frameLength as usize * 2]; // stereo interleaved
let mut out = vec![0u8; 8192];
let enc_info = encoder.encode(&pcm, &mut out).unwrap();
println!("encoded {} bytes", enc_info.output_size);
// flush remaining delay frames at EOS
while let Some(info) = encoder.flush(&mut out).unwrap() {
    println!("flush {} bytes", info.output_size);
}
```

```rust,no_run
use fdk_aac::dec::{Decoder, Transport};

// assume `encoded_bytes` comes from encoder output (see above)
let encoded_bytes = vec![0u8; 0]; // placeholder
let mut decoder = Decoder::new(Transport::Adts);
decoder.set_max_output_channels(2).unwrap();
let mut pcm = vec![0i16; 4096];
decoder.fill(&encoded_bytes).unwrap();
decoder.decode_frame(&mut pcm).unwrap();
let info = decoder.stream_info();
println!("{} Hz, {} ch, frameSize {} loudness {}",
    info.sampleRate, info.numChannels, info.frameSize, info.outputLoudness);
```

### Delay and gapless playback

Like the C reference `test-encode-decode.c`, the encoder reports `info.nDelay` and `info.nDelayCore` (in PCM samples per channel). For gapless playback, skip `nDelay * numChannels` samples at the start of the decoded output. `nDelay` includes SBR delay; `nDelayCore` excludes it for edit-list handling when SBR is signaled implicitly. Use `outputLoudness` (in `CStreamInfo::outputLoudness`, -1 = absent, else 0..231 steps of -0.25 dBFS) for loudness normalization via `AAC_DRC_REFERENCE_LEVEL`.

### Channel order

`EncoderParams::channel_order` defaults to `MPEG` (0: C, L, R, SL, SR, LFE for 5.1). For WAV input (L, R, C, LFE, SL, SR) set `ChannelOrder::Wav` (1) like the C `aac-enc.c` example does. Verify via `channel_types()` / `channel_indices()` from `CStreamInfo`.

## C++ reference parity

See `libAACenc/include/aacenc_lib.h` and `libAACdec/include/aacdecoder_lib.h` (in the original Fraunhofer `fdk-aac` repository, e.g. `https://github.com/mstorsjo/fdk-aac`) for complete parameter docs. Every `AACENC_PARAM` / `AACDEC_PARAM` constant from those headers is available via `fdk_aac_sys` for use with `set_param` / `get_param`.

## License

* This crate: MIT
* libfdk-aac: [Bespoke license. Based on BSD, free, no patent grant](https://fedoraproject.org/wiki/Licensing/FDK-AAC)
