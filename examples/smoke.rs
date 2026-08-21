use fdk_aac::dec::{Decoder, Transport as DecTransport};
use fdk_aac::enc::{
    AudioObjectType, BitRate, ChannelMode, ChannelOrder, Encoder, EncoderParams, Transport,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Basic stereo encode/decode – test ADTS streaming correctly (needs multiple frames buffered)
    let params = EncoderParams::new(
        BitRate::Cbr(64000),
        44100,
        Transport::Adts,
        ChannelMode::Stereo,
        AudioObjectType::Mpeg4LowComplexity,
    );
    let enc = Encoder::new(params)?;
    let info = enc.info()?;
    println!(
        "encoder info: frameLength={} inputChannels={} confSize={} nDelay={}",
        info.frameLength, info.inputChannels, info.confSize, info.nDelay
    );
    let conf = enc.conf()?;
    println!("conf bytes: {} {:02x?}", conf.len(), conf);

    let frame_len = info.frameLength as usize;
    let channels = info.inputChannels as usize;
    // encode 10 frames worth of silence (ADTS needs buffering)
    let mut all_encoded = Vec::new();
    for i in 0..10 {
        let pcm = vec![0i16; frame_len * channels];
        let mut out = vec![0u8; 8192];
        let enc_info = enc.encode(&pcm, &mut out)?;
        if i == 0 {
            println!(
                "first encode output_size={} first bytes {:02x?}",
                enc_info.output_size,
                &out[..std::cmp::min(8, enc_info.output_size)]
            );
        }
        all_encoded.extend_from_slice(&out[..enc_info.output_size]);
    }
    println!("total encoded {} bytes from 10 frames", all_encoded.len());

    // flush test
    let mut flush_buf = vec![0u8; 8192];
    let flush = enc.flush(&mut flush_buf)?;
    println!("flush result: {:?}", flush.map(|i| i.output_size));

    // generic set_param / get_param
    enc.set_param(fdk_aac_sys::AACENC_PARAM_AACENC_AFTERBURNER, 1)?;
    let val = enc.get_param(fdk_aac_sys::AACENC_PARAM_AACENC_AFTERBURNER);
    println!("afterburner param get: {}", val);

    // builder with advanced options and mono
    let adv_params = EncoderParams {
        afterburner: Some(true),
        bandwidth: Some(0),
        channel_order: Some(ChannelOrder::Wav),
        ..EncoderParams::new(
            BitRate::Cbr(32000),
            44100,
            Transport::Raw,
            ChannelMode::Mono,
            AudioObjectType::Mpeg4LowComplexity,
        )
    };
    let _enc2 = Encoder::builder(adv_params).build()?;
    println!("advanced builder ok");

    // 5.1
    let params51 = EncoderParams::new(
        BitRate::Cbr(128000),
        48000,
        Transport::Adts,
        ChannelMode::Mode1_2_2_1,
        AudioObjectType::Mpeg4LowComplexity,
    );
    let enc51 = Encoder::new(params51)?;
    let info51 = enc51.info()?;
    println!(
        "5.1 info frameLen={} channels={}",
        info51.frameLength, info51.inputChannels
    );
    let pcm51 = vec![0i16; info51.frameLength as usize * info51.inputChannels as usize];
    let mut out51 = vec![0u8; 8192];
    let ei51 = enc51.encode(&pcm51, &mut out51)?;
    println!("5.1 encode size {}", ei51.output_size);

    // transport variants
    for tr in [
        Transport::Raw,
        Transport::Adts,
        Transport::Latm,
        Transport::Loas,
    ] {
        let p = EncoderParams::new(
            BitRate::Cbr(64000),
            44100,
            tr,
            ChannelMode::Stereo,
            AudioObjectType::Mpeg4LowComplexity,
        );
        match Encoder::new(p) {
            Ok(e) => println!("transport {:?} ok, confSize {}", tr, e.info()?.confSize),
            Err(e) => println!("transport {:?} err {}", tr, e),
        }
    }

    // Decoder tests – ADTS streaming (fill 1024 chunks)
    let mut dec = Decoder::new(DecTransport::Adts);
    println!("decoder valid: {}", dec.is_valid());
    dec.set_max_output_channels(2)?;
    dec.set_conceal_method(1)?;
    println!("dec set param ok");
    // feed in 1024 chunks like file_decode
    let mut offset = 0;
    let mut decoded = 0;
    while offset < all_encoded.len() {
        let end = std::cmp::min(offset + 1024, all_encoded.len());
        let slice = &all_encoded[offset..end];
        let filled = dec.fill(slice)?;
        offset += filled;
        if filled != slice.len() {
            println!("fill partial {} vs {}", filled, slice.len());
        }
        loop {
            let mut pcm_out = vec![0i16; 8192];
            match dec.decode_frame(&mut pcm_out) {
                Ok(()) => {
                    decoded += 1;
                    if decoded == 1 {
                        let si = dec.stream_info();
                        println!(
                            "first decode ok sr={} ch={} fs={}",
                            si.sampleRate, si.numChannels, si.frameSize
                        );
                    }
                }
                Err(e) if e.code() == fdk_aac_sys::AAC_DECODER_ERROR_AAC_DEC_NOT_ENOUGH_BITS => {
                    break
                }
                Err(e) => {
                    println!("decode err {} valid={}", e, e.is_output_valid());
                    break;
                }
            }
        }
    }
    // drain
    loop {
        let mut pcm_out = vec![0i16; 8192];
        match dec.decode_frame(&mut pcm_out) {
            Ok(()) => decoded += 1,
            Err(_) => break,
        }
    }
    println!("total ADTS decoded frames {}", decoded);
    assert!(
        decoded >= 8,
        "expected at least 8 decoded frames, got {}",
        decoded
    );

    // Raw transport with ASC – single frame decode should succeed immediately
    let mut dec_raw = Decoder::new(DecTransport::Raw);
    dec_raw.config_raw(&conf)?;
    println!("raw config ok with {} bytes", conf.len());
    let raw_params = EncoderParams::new(
        BitRate::Cbr(64000),
        44100,
        Transport::Raw,
        ChannelMode::Stereo,
        AudioObjectType::Mpeg4LowComplexity,
    );
    let enc_raw = Encoder::new(raw_params)?;
    let raw_info = enc_raw.info()?;
    let raw_frame = raw_info.frameLength as usize * raw_info.inputChannels as usize;
    let pcm_raw = vec![0i16; raw_frame];
    let mut raw_out = vec![0u8; 8192];
    let raw_ei = enc_raw.encode(&pcm_raw, &mut raw_out)?;
    println!("raw encode size {}", raw_ei.output_size);
    let raw_encoded = &raw_out[..raw_ei.output_size];
    println!(
        "raw first bytes {:02x?}",
        &raw_encoded[..std::cmp::min(8, raw_encoded.len())]
    );
    let mut dec_raw2 = Decoder::new(DecTransport::Raw);
    let raw_conf = enc_raw.conf()?;
    dec_raw2.config_raw(&raw_conf)?;
    dec_raw2.fill(raw_encoded)?;
    let mut pcm_raw_out = vec![0i16; 8192];
    dec_raw2.decode_frame(&mut pcm_raw_out)?;
    println!(
        "raw decode ok sr={} ch={}",
        dec_raw2.stream_info().sampleRate,
        dec_raw2.stream_info().numChannels
    );

    let mut dec_loas = Decoder::with_layers(DecTransport::Loas, 1);
    println!("loas decoder valid {}", dec_loas.is_valid());
    dec_loas.set_qmf_lowpower(0)?;
    dec_loas.clear_buffer()?;
    println!("loas params ok");

    // lib info
    let enc_lib = fdk_aac::enc::get_lib_info()?;
    let enc_ver = unsafe { std::ffi::CStr::from_ptr(enc_lib.versionStr.as_ptr()) };
    println!("enc lib version: {:?}", enc_ver);
    let dec_lib = fdk_aac::dec::get_lib_info()?;
    let dec_ver = unsafe { std::ffi::CStr::from_ptr(dec_lib.versionStr.as_ptr()) };
    println!("dec lib version: {:?}", dec_ver);

    // ancillary encode
    let params_anc = EncoderParams::new(
        BitRate::Cbr(64000),
        44100,
        Transport::Adts,
        ChannelMode::Stereo,
        AudioObjectType::Mpeg4LowComplexity,
    );
    let enc_anc = Encoder::new(params_anc)?;
    let mut out_anc = vec![0u8; 8192];
    let pcm_tmp = vec![0i16; frame_len * channels];
    let ei_anc = enc_anc.encode_ancillary(&pcm_tmp, b"test anc", &mut out_anc)?;
    println!(
        "anc encode size {} anc consumed {}",
        ei_anc.output_size, ei_anc.ancillary_consumed
    );

    // DRC params
    let mut dec2 = Decoder::new(DecTransport::Adts);
    dec2.set_drc_boost(100)?;
    dec2.set_drc_reference_level(96)?;
    println!("drc params ok");

    // test ancillary decode
    let mut dec_anc = Decoder::new(DecTransport::Adts);
    dec_anc.fill(&all_encoded[..1024])?;
    // ancillary buffer
    let mut anc_buf = vec![0u8; 100];
    let _ = dec_anc.anc_data_init(&mut anc_buf);
    println!("anc init ok");

    // free bytes
    println!("free bytes {}", dec_anc.get_free_bytes()?);

    // raw isobmff
    let mut dec_iso = Decoder::new(DecTransport::Raw);
    let _ = dec_iso.raw_isobmff_data(&[0u8; 0]);
    println!("isobmff call ok (empty)");

    println!("ALL SMOKE TESTS PASSED");
    Ok(())
}
