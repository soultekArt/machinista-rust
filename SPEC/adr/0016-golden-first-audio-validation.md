# 0016 - Golden-first audio validation against the original C++ engine

Status: accepted (2026-12-20)

## Context

FEATURE.md section 11.4 requires golden WAV renders from the original C++ engine for the test
tone, sampler, synth, effects and live FX, compared by peak/RMS/max-sample tolerance. Milestones 1
and 2 implemented self-contained Rust audio tests and protocol/project/timing golden fixtures,
but no C++ golden audio renders. Milestone 3 ports the DSP-heavy mixer, synth and effects where
subtle math differences matter most.

## Decision

- Before and alongside Milestone 3 DSP work, build a reproducible offline golden-capture pipeline
  from the read-only original C++ engine (`audio_engine --offline-render` or the equivalent
  original tool) and commit golden WAV fixtures for: test tone, sampler zone/loop/trim rendering,
  a built-in synth patch, a native effect chain and a live-FX chain.
- Rust renders are compared with the same engine graph by peak, RMS and max sample difference
  within documented tolerances; each ported DSP algorithm gets its own golden test.
- Retrofit a golden comparison for the existing Milestone 2 sampler (and tone where possible) as
  part of the M3 golden ticket, alongside the existing Rust unit tests.
- Keep the original Python `validate_project` read-back as the project oracle; both oracles remain
  development/test dependencies only and are never runtime dependencies. The original checkout
  stays read-only; fixture generation writes only into this repository.

## Consequences

- Golden audio fixtures and generators become part of `fixtures/`/`scripts/` and the full gate;
  the C++ oracle checkout remains optional for source builds but required to regenerate fixtures.
- New DSP cannot land without a tolerance-checked comparison against the original where an oracle
  exists; pure new features without an original counterpart still need offline render tests.
- Milestone 3 scope includes the golden capture pipeline and sampler retrofit before or with the
  mixer/synth/effects tickets, not after.

## Alternatives

- Golden tests for new DSP only, without retrofitting M2: rejected because the sampler is the
  foundation the M3 mixer feeds and needs the same guard.
- Rust-only reference tests: rejected because they cannot catch parity drift from the original
  sound and export behaviour.
