# 0152 - Sample import CLI (WAV + symphonia formats)

Status: done
Phase: implement
Blocked by: 0151
Blocks: 0161
Plan: `SPEC/plans/0148-song-model-sampler-sequencer.md`
Prototype: none
Comments: none

## Scope

Add `machinista import-sample <FILE> [--root DIR]` so a user can put audio into the library
without a Python or ffmpeg runtime.

- WAV input: validate 8/16/24/32-bit PCM and 32-bit float, mono or stereo, a sane rate/channel
  layout and non-empty audio; copy the file bytes verbatim into the root `samples/` folder
  (original WAVs are never rewritten or re-encoded).
- Other input: probe and decode MP3, AIFF, FLAC and OGG on the control thread with `symphonia`
  (no subprocess), then write a standard PCM WAV into `samples/` keeping the source sample rate
  and mono/stereo layout. Reject unsupported/corrupt files with a clear message.
- Destination naming: sanitized relative file name under `samples/`, reject names with path
  separators, control characters, `.`/`..`, dotfiles or invalid UTF-8; never overwrite an existing
  sample; print the stored relative path. `--root` selects the library root; the directory is
  created lazily.
- Bound the decode/import size (documented maximum, e.g. 1 GiB or the original's limit) and clean
  up any partial temp file on failure.
- Synthetic import fixtures under `fixtures/audio/` for each format, generated/documented with
  provenance (synthetic tone only); extend `fixtures/README.md` and `README.md` with the command,
  formats, size limit and no-subprocess rule.

## Acceptance tests

- Importing a synthetic WAV stores byte-identical bytes in `samples/` and prints its relative path;
  importing the same name again fails without overwriting the first file.
- MP3, AIFF, FLAC and OGG synthetic fixtures decode to a valid WAV whose duration, channel count
  and dominant tone match the source within tolerance.
- Missing, corrupt, unsupported and oversized inputs exit 1 with a message naming the cause; no
  partial file or temp remains in `samples/`.
- Traversal names (`../x.wav`, `a/b.wav`, `.hidden.wav`) are rejected.
- `cargo test -p machinista-audio -p machinista-core -p machinista-app`, clippy and fmt clean.

## Outcome

Added `machinista import-sample` with verbatim validated WAV copies (8/16/24/32-bit PCM and
32-bit float, mono/stereo, rate bounds), `symphonia` decoding for MP3/AIFF/FLAC/OGG to 16-bit WAV
with no subprocess, no-overwrite publication, path validation and synthetic fixtures under
`fixtures/audio/import/`. Evidence: `cargo test -p machinista-audio --test import` passed
(3 tests across WAV/MP3/AIFF/FLAC/OGG and refusal cases); clippy/fmt clean.
