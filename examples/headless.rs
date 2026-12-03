//! A headless recorder: two live sources in this process, recorded into a take with a stem
//! each and a mix, written to a folder (the first argument, or a temporary folder).
use weirdnet_audio_record::*;
use weirdnet_audio_stream::{BufferPolicy, Frame, Publisher, StreamEvent, StreamInfo};

fn main() -> Result<(), RecordError> {
    let sr = 48_000u32;
    let block = 480usize;
    let sources = [("drums-1", 110.0f32, 0u32), ("drums-2", 220.0, 96)];
    let mut take = Take::new("headless-take", sr);
    for (name, hz, latency) in sources {
        let p = Publisher::new(StreamInfo::pcm_f32(name, name, sr, 1));
        let mut l = p.listen(BufferPolicy { max_frames: 1024, ..Default::default() });
        let mut rec = StemRecorder::for_stream(&p.info());
        for seq in 0..100u64 {
            let at = seq as usize * block;
            let s: Vec<f32> = (at..at + block).map(|n| (n as f32 * hz * std::f32::consts::TAU / sr as f32).sin() * 0.2).collect();
            p.send(Frame::pcm_f32(seq, at as u64, 1, &s)).expect("send");
        }
        p.finish();
        while let Ok(Some(e)) = l.try_next() {
            if let StreamEvent::Frame(f) = e {
                rec.push_frame(&f);
            }
        }
        let stem = rec.finish().expect("audio arrived");
        take.add(
            &format!("{name}/dry"),
            SourceKind::Stem,
            stem,
            LatencyRecord { frames: latency, quality: LatencyQuality::Reported, how: "example".into() },
            Some(name),
        )?;
    }
    let dir = std::env::args().nth(1).map(std::path::PathBuf::from).unwrap_or_else(|| std::env::temp_dir().join("weirdnet-headless-take"));
    take.write(&dir)?;
    let (start, end) = take.range();
    println!("wrote {} sources and mix.wav to {}; aligned range {start}..{end} frames", take.manifest().sources.len(), dir.display());
    Ok(())
}
