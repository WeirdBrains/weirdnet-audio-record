//! Stems, gaps, takes, alignment, mixes, offsets and files.
use weirdnet_audio_record::*;
use weirdnet_audio_stream::{BufferPolicy, Frame, Publisher, StreamEvent, StreamInfo};

const SR: u32 = 48_000;

fn lat(frames: u32) -> LatencyRecord {
    LatencyRecord { frames, quality: LatencyQuality::Measured, how: "test".into() }
}

fn ramp(n: usize, from: f32) -> Vec<f32> {
    (0..n).map(|i| from + i as f32).collect()
}

fn stem(start: u64, samples: Vec<f32>) -> Stem {
    let mut r = StemRecorder::new(1, SR);
    r.push(start, &samples);
    r.finish().unwrap()
}

fn tmp(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("wn-record-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    d
}

#[test]
fn a_stem_fills_gaps_and_ignores_repeats() {
    let mut r = StemRecorder::new(2, SR);
    assert!(r.stem().is_none());
    r.push(100, &[1.0, 1.0, 2.0, 2.0]); // frames 100, 101
    r.push(104, &[5.0, 5.0]); // 102 and 103 missing
    r.push(104, &[9.0, 9.0, 6.0, 6.0]); // 104 again, then 105
    r.push(50, &[0.5; 8]); // before the start: dropped
    assert_eq!(r.duplicates(), 1 + 4);
    let s = r.finish().unwrap();
    assert_eq!((s.start, s.frames(), s.end()), (100, 6, 106));
    assert_eq!(s.samples, [1.0, 1.0, 2.0, 2.0, 0.0, 0.0, 0.0, 0.0, 5.0, 5.0, 6.0, 6.0]);
    assert_eq!(s.gaps, [Gap { at: 102, frames: 2 }]);
}

#[test]
fn stems_come_from_stream_frames() {
    let p = Publisher::new(StreamInfo::pcm_f32("dm1", "Drums", SR, 1));
    let mut l = p.listen(BufferPolicy::default());
    let mut r = StemRecorder::for_stream(&p.info());
    for seq in 0..4u64 {
        if seq == 2 {
            continue; // lost on the way
        }
        p.send(Frame::pcm_f32(seq, seq * 4, 1, &ramp(4, seq as f32 * 10.0))).unwrap();
    }
    while let Ok(Some(e)) = l.try_next() {
        if let StreamEvent::Frame(f) = e {
            r.push_frame(&f);
        }
    }
    let s = r.finish().unwrap();
    assert_eq!(s.frames(), 16);
    assert_eq!(s.gaps, [Gap { at: 8, frames: 4 }]);
    assert_eq!(&s.samples[12..], &[30.0, 31.0, 32.0, 33.0]);
}

#[test]
fn aligned_sources_have_equal_length_and_the_mix_is_their_sum() {
    let mut t = Take::new("take-1", SR);
    t.add("dm1", SourceKind::Stem, stem(1000, ramp(100, 0.0)), lat(0), None).unwrap();
    t.add("dm2", SourceKind::Stem, stem(1010, ramp(50, 1000.0)), lat(0), None).unwrap();
    assert_eq!(t.range(), (1000, 1100));
    let a = t.aligned("dm1").unwrap();
    let b = t.aligned("dm2").unwrap();
    assert_eq!(a.len(), 100);
    assert_eq!(b.len(), 100);
    assert_eq!(b[..10], [0.0; 10]);
    assert_eq!(b[10], 1000.0);
    assert_eq!(b[60..], [0.0; 40]);
    let m = t.render_mix().unwrap();
    for i in 0..100 {
        assert_eq!(m[i], a[i] + b[i]);
    }
}

#[test]
fn latency_moves_a_source_earlier_and_a_trim_re_aligns() {
    let mut t = Take::new("t", SR);
    // the same click, heard by the second source 64 frames late (its reported latency)
    let mut click = vec![0.0; 200];
    click[50] = 1.0;
    let mut late = vec![0.0; 200];
    late[114] = 1.0;
    t.add("ref", SourceKind::Stem, stem(0, click), lat(0), None).unwrap();
    t.add("dev", SourceKind::DeviceOutput, stem(0, late), lat(64), Some("dm1")).unwrap();
    let dev = t.aligned("dev").unwrap();
    let r = t.aligned("ref").unwrap();
    let (start, _) = t.range();
    assert_eq!(start, -64);
    assert_eq!(dev.iter().position(|x| *x == 1.0), r.iter().position(|x| *x == 1.0), "the clicks line up");
    // a manual trim of +3 moves it 3 frames earlier
    t.set_trim("dev", 3).unwrap();
    let dev = t.aligned("dev").unwrap();
    let r = t.aligned("ref").unwrap();
    assert_eq!(dev.iter().position(|x| *x == 1.0).unwrap() + 3, r.iter().position(|x| *x == 1.0).unwrap());
    assert_eq!(t.manifest().sources[1].offset(), 67);
    assert_eq!(t.manifest().sources[1].group.as_deref(), Some("dm1"));
}

#[test]
fn estimate_offset_recovers_a_simulated_latency() {
    // a noise burst from a fixed generator
    let mut x = 12345u32;
    let burst: Vec<f32> = (0..2000)
        .map(|i| {
            x = x.wrapping_mul(1_103_515_245).wrapping_add(12345);
            if (500..800).contains(&i) { (x >> 16) as f32 / 32768.0 - 1.0 } else { 0.0 }
        })
        .collect();
    for latency in [0usize, 7, 128, 333] {
        let mut delayed = vec![0.0; latency];
        delayed.extend_from_slice(&burst);
        delayed.truncate(burst.len());
        assert_eq!(estimate_offset(&burst, &delayed, 400), latency as i64, "latency {latency}");
    }
    assert_eq!(estimate_offset(&burst[10..], &burst, 50), 10, "the reference starts 10 frames into the signal");
}

#[test]
fn a_take_refuses_bad_sources() {
    let mut t = Take::new("t", SR);
    t.add("a", SourceKind::Stem, stem(0, vec![0.0; 4]), lat(0), None).unwrap();
    assert!(matches!(t.add("a", SourceKind::Stem, stem(0, vec![0.0; 4]), lat(0), None), Err(RecordError::Duplicate(_))));
    let mut other = StemRecorder::new(1, 44_100);
    other.push(0, &[0.0; 4]);
    assert!(matches!(t.add("b", SourceKind::Stem, other.finish().unwrap(), lat(0), None), Err(RecordError::SampleRate)));
    let mut st = StemRecorder::new(2, SR);
    st.push(0, &[0.0; 8]);
    t.add("c", SourceKind::Stem, st.finish().unwrap(), lat(0), None).unwrap();
    assert!(matches!(t.render_mix(), Err(RecordError::Channels)));
    assert!(matches!(t.set_trim("zz", 1), Err(RecordError::Unknown(_))));
}

#[test]
fn wav_files_round_trip() {
    let mut buf = Vec::new();
    let samples = [0.0, 0.5, -0.5, 1.0, -1.0, 0.25];
    wav::write_f32(&mut buf, SR, 2, &samples).unwrap();
    assert_eq!(&buf[0..4], b"RIFF");
    assert_eq!(u32::from_le_bytes(buf[4..8].try_into().unwrap()) as usize, buf.len() - 8);
    assert_eq!(wav::read_f32(&buf[..]).unwrap(), (SR, 2, samples.to_vec()));
    assert!(wav::read_f32(&b"RIFF0000WAVX"[..]).is_err());
    assert!(wav::read_f32(&buf[..40]).is_err(), "truncated");
}

#[test]
fn a_take_writes_and_loads_and_re_exports_after_a_trim() {
    let dir = tmp("take");
    let mut t = Take::new("take-7", SR);
    t.add("dm1/dry", SourceKind::Stem, stem(0, ramp(10, 1.0)), lat(2), Some("dm1")).unwrap();
    t.add("dm2/dry", SourceKind::Stem, stem(0, ramp(10, 100.0)), lat(0), Some("dm2")).unwrap();
    t.write(&dir).unwrap();
    for f in ["dm1_dry.wav", "dm2_dry.wav", "mix.wav", "manifest.json"] {
        assert!(dir.join(f).exists(), "{f}");
    }
    let back = Take::load(&dir).unwrap();
    assert_eq!(back.manifest(), t.manifest());
    assert_eq!(back.render_mix().unwrap(), t.render_mix().unwrap());
    let (_, _, mix) = wav::load(&dir.join("mix.wav")).unwrap();
    assert_eq!(mix, t.render_mix().unwrap());
    // trim and export aligned: equal lengths, the shift applied
    let mut back = back;
    back.set_trim("dm2/dry", -1).unwrap();
    let out = tmp("export");
    back.export_aligned(&out).unwrap();
    let (_, _, a) = wav::load(&out.join("dm1_dry.wav")).unwrap();
    let (_, _, b) = wav::load(&out.join("dm2_dry.wav")).unwrap();
    assert_eq!(a.len(), b.len());
    assert_eq!(back.range(), (-2, 11));
    assert_eq!(b[3], 100.0, "dm2 moved one frame later than its raw start");
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(&out);
}

#[test]
fn talkback_is_kept_beside_the_music_and_never_mixed() {
    let mut t = Take::new("take-tb", SR);
    t.add("dm1", SourceKind::Stem, stem(0, ramp(10, 1.0)), lat(0), None).unwrap();
    t.add("voice", SourceKind::Talkback, stem(0, vec![0.5; 10]), lat(0), None).unwrap();
    let m = t.render_mix().unwrap();
    assert_eq!(m, t.aligned("dm1").unwrap(), "the mix is the music only");
    assert_eq!(t.aligned("voice").unwrap(), vec![0.5; 10], "the voice is in the take on its own");
}
