# Changelog

## [Unreleased]

## [0.3.0] - 2026-12-04

- Breaking: streams now come from `weirdnet-streaming` 0.1 (the successor of `weirdnet-audio-stream`), so `Frame` and `StreamInfo` in the API are its types.

## [0.2.0] - 2026-12-03

### Added

- `SourceKind::Talkback`: a person's talkback voice in a take, kept beside the music and never in the mix.

## [0.1.0] - 2026-12-02

First release: stem recording with gap handling, takes with latency records, offsets and trims, alignment and mixing, offset estimation, WAV and manifest files, and a headless recorder example.
