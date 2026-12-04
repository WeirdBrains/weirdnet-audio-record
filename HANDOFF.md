# Handoff

Running log for [weirdnet-audio-record](https://github.com/WeirdBrains/weirdnet-audio-record), newest first. Shared rules: the collective `AGENTS.md` and this repo's [AGENTS.md](AGENTS.md).

## 2026-12-04 - Released 0.3.0: streams from weirdnet-streaming

Tag v0.3.0, published on crates.io after green CI on 299cfc5. `Frame` and `StreamInfo` in the API are now the types of weirdnet-streaming 0.1 (the successor of weirdnet-audio-stream), a breaking change, so a minor bump.

## 2026-12-03 - Released 0.2.0: talkback kind

- Released `weirdnet-audio-record` 0.2.0 (tag v0.2.0) after green CI on 06c78f7. On [crates.io](https://crates.io/crates/weirdnet-audio-record/0.2.0).
- What changed: `SourceKind::Talkback`, a talkback voice kept in a take beside the music and never in the mix (SongNotes C6). A new variant, hence 0.2.0; no user matched the enum exhaustively.
- Checks run: fmt, clippy `-D warnings`, docs `-D warnings`, 9 tests including `talkback_is_kept_beside_the_music_and_never_mixed`.

## 2026-12-02 - Released 0.1.0

Tag v0.1.0, release commit fb7a2f4, published on crates.io after green CI on a0f5eba.

## 2026-12-02 - First version

**What changed:** the whole crate: `StemRecorder` and `Stem` (gaps, repeats), `Take` with `Manifest` and `SourceEntry` (kind, latency record, offset, trim, group), `aligned`, `render_mix`, `write`, `load`, `export_aligned`, `mix`, `estimate_offset`, the `wav` module, and the `headless` example.

**Checks:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (8 tests: gaps and repeats, stems from stream frames with a lost frame, equal lengths and mix equals the sum, latency and trim alignment, offset recovery for several simulated latencies, refusals, WAV round trip, take write, load and re-export after a trim), `cargo run --example headless`.

**Not tested:** recording from real devices or over the network for a long take; memory use for long takes (everything is held in memory).

**What's left:** streaming to disk for long takes; reading the sender reports planned in weirdnet-streaming to fill latency records automatically; a resampler for sources at other rates.

**Next:** the drum machine's P6e headless recorder and the monitor app (S1b) record through this crate.
