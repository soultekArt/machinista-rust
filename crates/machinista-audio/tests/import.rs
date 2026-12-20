//! Sample import contract (ticket 0152): verbatim WAV, symphonia formats and refusal paths.

use std::path::PathBuf;

use machinista_audio::{MAX_IMPORT_BYTES, decode_wav, import_sample};
use machinista_core::Library;

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/audio/import")
}

fn library() -> (tempfile::TempDir, Library) {
    let dir = tempfile::tempdir().expect("temp dir");
    let library = Library::new(dir.path());
    (dir, library)
}

fn dominant(samples: &[f32], channels: u16, rate: u32, frequency: f32) -> f32 {
    let omega = std::f32::consts::TAU * frequency / rate as f32;
    let coeff = 2.0 * omega.cos();
    let (mut s1, mut s2) = (0.0f32, 0.0f32);
    for frame in samples.chunks_exact(usize::from(channels)) {
        let sample = frame[0];
        let s0 = sample + coeff * s1 - s2;
        s2 = s1;
        s1 = s0;
    }
    s1 * s1 + s2 * s2 - coeff * s1 * s2
}

#[test]
fn a_wav_is_copied_verbatim_and_not_overwritten() {
    let (_dir, library) = library();
    let source = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/audio/pad1-440.wav");
    let original = std::fs::read(&source).expect("read wav");
    let result = import_sample(&source, &library, None).expect("import");
    assert_eq!(result.relative, "samples/pad1-440.wav");
    assert_eq!(result.sample_rate, 48_000);
    assert_eq!(result.channels, 1);
    assert_eq!(result.frames, 48_000);
    assert_eq!(std::fs::read(&result.path).expect("stored"), original);
    let error = import_sample(&source, &library, None).expect_err("duplicate");
    assert!(error.to_string().contains("already exists"), "{error}");
    assert_eq!(
        std::fs::read(&result.path).expect("still original"),
        original
    );
}

#[test]
fn compressed_and_container_formats_decode_to_a_tone_wav() {
    for (name, extension) in [
        ("tone-440.mp3", "mp3"),
        ("tone-440.aiff", "aiff"),
        ("tone-440.flac", "flac"),
        ("tone-440.ogg", "ogg"),
    ] {
        let (_dir, library) = library();
        let source = fixtures().join(name);
        let result = import_sample(&source, &library, None).expect(name);
        assert_eq!(result.format, extension, "{name}");
        assert!(result.relative.ends_with(".wav"), "{}", result.relative);
        assert_eq!(result.channels, 1, "{name}");
        assert_eq!(result.sample_rate, 44_100, "{name}");
        assert!(
            (result.frames as i64 - 11_025).abs() < 2_500,
            "{name}: {}",
            result.frames
        );
        let (rate, channels, samples) = decode_wav(&result.path).expect("decode stored");
        assert_eq!((rate, channels), (44_100, 1));
        let peak = samples
            .iter()
            .fold(0.0f32, |peak, value| peak.max(value.abs()));
        assert!(peak > 0.05, "{name} peak {peak}");
        let tone = dominant(&samples, channels, rate, 440.0);
        let elsewhere = dominant(&samples, channels, rate, 880.0);
        assert!(tone > elsewhere * 5.0, "{name}: {tone} vs {elsewhere}");
        let _ = name;
    }
}

#[test]
fn import_rejects_bad_names_and_corrupt_files_without_partial_output() {
    let (dir, library) = library();
    let samples_dir = dir.path().join("samples");
    let wav = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/audio/pad1-440.wav");
    for name in ["../escape.wav", "a/b.wav", ".hidden.wav", "bad\\name.wav"] {
        let error = import_sample(&wav, &library, Some(name)).expect_err("bad name");
        assert!(
            error.to_string().contains("invalid sample name"),
            "{name}: {error}"
        );
    }
    let corrupt = dir.path().join("corrupt.wav");
    std::fs::write(&corrupt, b"not a wav").expect("write");
    let error = import_sample(&corrupt, &library, None).expect_err("corrupt");
    assert!(error.to_string().contains("invalid WAV"), "{error}");
    let unsupported = dir.path().join("note.txt");
    std::fs::write(&unsupported, b"hello").expect("write");
    let error = import_sample(&unsupported, &library, None).expect_err("unsupported");
    assert!(
        error.to_string().contains("not a supported sample"),
        "{error}"
    );
    let missing =
        import_sample(&dir.path().join("missing.wav"), &library, None).expect_err("missing");
    assert!(missing.to_string().contains("missing.wav"), "{missing}");
    assert!(
        !samples_dir.exists()
            || std::fs::read_dir(&samples_dir)
                .expect("list")
                .flatten()
                .all(|entry| !entry.file_name().to_string_lossy().starts_with(".import-"))
    );
    const { assert!(MAX_IMPORT_BYTES == 1024 * 1024 * 1024) };
}
