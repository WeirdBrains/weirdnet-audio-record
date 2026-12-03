# weirdnet-audio-record

[![crates.io](https://img.shields.io/crates/v/weirdnet-audio-record.svg)](https://crates.io/crates/weirdnet-audio-record)
[![docs.rs](https://docs.rs/weirdnet-audio-record/badge.svg)](https://docs.rs/weirdnet-audio-record)

Recording for Weirdnet audio: stems, device outputs and a mix from streams, latency records, take manifests with per-source offsets, gap handling, alignment and re-alignment on export.

Part of [Weirdnet](https://net.weirdbrains.com) by [Weird Brains](https://weirdbrains.com). BSD-3-Clause.

## What it does

- **Stems** (`StemRecorder`): audio placed by its position on the session clock, from raw samples or raw PCM stream frames ([weirdnet-audio-stream](https://crates.io/crates/weirdnet-audio-stream)). Missing audio becomes silence and is noted as a gap; audio that arrives twice is ignored.
- **Takes** (`Take`): sources of three kinds (a stem, a device output, a recorded mix), each with a latency record ([weirdnet-audio-route](https://crates.io/crates/weirdnet-audio-route)'s `PortLatency`), an offset computed from it, a manual trim and an optional group that pairs a source's stem with its device output.
- **Alignment**: `aligned` shifts each source by its offset and cuts all of them to the same range; `render_mix` sums the stems. Change a trim and export again to re-align.
- **Measuring latency**: `estimate_offset` finds the lag of a delayed copy of a test signal by cross-correlation.
- **Files**: `write` saves the raw sources, the rendered `mix.wav` and `manifest.json`; `load` reads them back; `export_aligned` writes aligned sources. WAV is 32-bit float (16-bit PCM is read too).

```sh
cargo run --example headless
```
