# fdk-aac [![docs](https://docs.rs/fdk-aac/badge.svg)](https://docs.rs/fdk-aac)

Rust bindings for libfdk-aac (Fraunhofer FDK AAC Codec), covering AAC-LC / HE-AAC / HE-AACv2 / AAC-LD / AAC-ELD encoding and decoding.

Ported and expanded from [haileys/fdk-aac-rs](https://github.com/haileys/fdk-aac-rs) with full parity to the C++ reference `fdk-aac` library (`libAACenc` / `libAACdec`).

## Features vs C++ reference

All major `aacenc_lib.h` / `aacdecoder_lib.h` APIs are now exposed:

### Encoder (`fdk_aac::enc`)
- Full `CHANNEL_MODE` support: mono, stereo, 3ch, 4ch, 5ch, 5.1, 6.1, 7.1 (back/top_front/rear_surround/front_center), ELDv2 212
- Full `TRANSPORT_TYPE` support: Raw, ADIF, ADTS, LATM (MCP1/MCP0), LOAS
- `AudioObjectType`: LC, HE-AAC, HE-AACv2, LD, ELD, MPEG-2 variants
- Bitrate control: CBR + 5 VBR modes, `peak_bitrate`
- Advanced params: `afterburner`, `sbr_mode`/`sbr_ratio`, `granule_length`, `channel_order` (MPEG/WAV), `bandwidth`, `signaling_mode`, `header_period`, `tpsubframes`, `audiomux_version`, `protection` (ADTS CRC), `ancillary_bitrate`, `metadata_mode`
- Generic `set_param` / `get_param` (any `AACENC_PARAM`), `conf()` extraction, `get_lib_info()`
- Encode with ancillary data (`encode_ancillary`), flush/EOF handling (`flush`, `drain_flush`)
- Builder API: `Encoder::builder(params).afterburner(true).sbr_mode(1).build()`
- Dynamic handle allocation based on channel count (no longer hard-coded stereo)

### Decoder (`fdk_aac::dec`)
- Full `TRANSPORT_TYPE` support: Raw, ADIF, ADTS, LATM, LOAS, DRM + multi-layer `with_layers`
- Generic `set_param` for all `AACDEC_PARAM`: dual-channel mode, channel mapping, limiter, concealment, DRC (boost/attenuation/reference/heavy), QMF low-power, metadata profile, etc.
- Flags for `aacDecoder_DecodeFrame`: `DEC_CONCEAL`, `DEC_FLUSH`, `DEC_INTR`, `DEC_CLRHIST` + helpers `conceal_frame`, `flush_frame`
- Ancillary data: `anc_data_init` / `anc_data_get`
- `get_free_bytes`, `raw_isobmff_data`, `stream_info`, `decoded_frame_size`
- `DecoderError` helpers: `is_output_valid`, `is_init_error`, `is_decode_error` (mirrors `IS_OUTPUT_VALID` macro)
- `get_lib_info()`

## Building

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
println!("{} Hz, {} ch, frameSize {}", info.sampleRate, info.numChannels, info.frameSize);
```

## C++ reference parity

See `libAACenc/include/aacenc_lib.h` and `libAACdec/include/aacdecoder_lib.h` (in the original Fraunhofer `fdk-aac` repository, e.g. `https://github.com/mstorsjo/fdk-aac`) for complete parameter docs. Every `AACENC_PARAM` / `AACDEC_PARAM` constant from those headers is available via `fdk_aac_sys` for use with `set_param` / `get_param`.

## License

* This crate: MIT
* libfdk-aac: [Bespoke license. Based on BSD, free, no patent grant](https://fedoraproject.org/wiki/Licensing/FDK-AAC)
