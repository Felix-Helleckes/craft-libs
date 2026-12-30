//! The length `probe` reports for an MP3 with a LAME tag is the length `decode` produces.

use craft_audio::{decode, probe};

/// A silent MPEG-1 Layer III frame: 128 kbps, 44.1 kHz, stereo, zero side info.
fn frame() -> Vec<u8> {
    let mut frame = vec![0u8; 417];
    frame[..4].copy_from_slice(&[0xFF, 0xFB, 0x90, 0x00]);
    frame
}

/// An Info frame (no optional fields) with a LAME tag giving `delay` and `padding`, then
/// `frames` audio frames.
fn tagged_mp3(frames: usize, delay: u16, padding: u16) -> Vec<u8> {
    let mut info = frame();
    // after the header and the 32 bytes of stereo side info: the tag id and its flags
    info[36..40].copy_from_slice(b"Info");
    info[44..48].copy_from_slice(b"LAME");
    // delay and padding, 12 bits each, 21 bytes into the LAME tag
    info[65..68].copy_from_slice(&[(delay >> 4) as u8, ((delay & 15) << 4) as u8 | (padding >> 8) as u8, padding as u8]);
    [info, frame().repeat(frames)].concat()
}

#[test]
fn mp3_probe_length_matches_the_decoded_length() {
    // End padding 0 is what a stream copy cut leaves: less than the decoder's own delay, so the
    // decoded audio ends before the frames' samples less the delay and the padding.
    for padding in [0, 1296] {
        let file = tagged_mp3(8, 576, padding);
        let (_, buf) = decode(&file, Some("mp3")).unwrap();
        // the frames' samples less the encoder's delay and the larger of padding and decoder delay
        assert_eq!(buf.frames() as u64, 8 * 1152 - 576 - u64::from(padding.max(529)), "decoded frames, end padding {padding}");
        assert_eq!(probe(&file, Some("mp3")).unwrap().frames, buf.frames() as u64, "probed frames, end padding {padding}");
    }
}

/// Scratch: files of ffmpeg and LAME, with the length ffmpeg decodes; `cut*` are stream copies.
#[test]
fn rv_real_files_have_the_length_ffmpeg_decodes() {
    let files: [(&str, &[u8], u64); 4] = [
        ("a", include_bytes!("../fixtures/rv/a.mp3"), 132_300),
        ("b", include_bytes!("../fixtures/rv/b.mp3"), 66_679),
        ("cut", include_bytes!("../fixtures/rv/cut.mp3"), 44_399),
        ("cut22", include_bytes!("../fixtures/rv/cut22.mp3"), 21_935),
    ];
    let got: Vec<_> =
        files.iter().map(|(n, f, _)| (*n, probe(f, Some("mp3")).unwrap().frames, decode(f, Some("mp3")).unwrap().1.frames() as u64)).collect();
    let want: Vec<_> = files.iter().map(|&(n, _, len)| (n, len, len)).collect();
    assert_eq!(got, want);
}

/// Scratch: the paddings around the decoder's delay, and streams about as short as the skip.
#[test]
fn rv_boundaries() {
    for frames in [1, 2, 8] {
        for delay in [0, 576, 1105, 4095] {
            for padding in [0, 1, 528, 529, 530, 4095] {
                let file = tagged_mp3(frames, delay, padding);
                let want = (frames as u64 * 1152).saturating_sub(u64::from(delay) + u64::from(padding.max(529)));
                let probed = probe(&file, Some("mp3")).map(|i| i.frames).ok();
                let decoded = decode(&file, Some("mp3")).map(|(_, b)| b.frames() as u64).ok();
                assert_eq!((probed, decoded), (Some(want), Some(want)), "{frames} frames, delay {delay}, padding {padding}");
            }
        }
    }
}

/// Scratch: blocks and a seek near the end agree with the length.
#[test]
fn rv_seek_near_the_end() {
    use craft_audio::{DecodeOptions, Decoder};
    let file = include_bytes!("../fixtures/rv/cut.mp3");
    let whole = decode(file, Some("mp3")).unwrap().1;
    let len = whole.frames() as u64;
    for at in [0, 5000, len - 700, len - 1] {
        let mut d = Decoder::from_bytes(file, Some("mp3"), &DecodeOptions::default()).unwrap();
        assert_eq!(d.info().frames, len);
        assert_eq!(d.seek(at).unwrap(), at);
        let mut n = 0;
        while let Some(b) = d.next_block().unwrap() {
            n += b.frames() as u64;
        }
        assert_eq!(n, len - at, "from {at}");
    }
}
