# 0013 - Port the MK2 controller core before the mixer, synth and effects

Status: accepted (2026-12-20)

## Context

Milestones 0-2 delivered the protocol codecs, the audio host, the typed project model, the sampler,
the 96-PPQ sequencer, MIDI clock and a read-only library. `machinista run` still only maps pads and
a few transport buttons; it renders no live display frames or LED state and has no editing
workflow, and live pad/MIDI input only reaches group 0. The original Machinista is a
controller-first groove box: its screens, buttons and encoders are the primary music-making
surface. Following the original milestone table straight to mixer/synth/effects would leave the
product an engine without a usable station.

## Decision

Insert **Phase 2.5 - MK2 controller core** before Milestone 3, recorded in plan 0169.

- Port the core MK2 music-making workflows and screens from the original `app/` controller,
  display and LED modules: live session pipeline and status/transport, group/pad/scene selection,
  BROWSE samples/presets with pad assignment and preset apply, STEP/EVENT/pattern editing,
  real-time pattern recording, scene/song/basic clip handling, and project save. Golden display
  frames are generated from the read-only original renderer.
- Mixer, synth, effects, sampling, slice/chop and audio-recording screens are added with their
  DSP in Milestones 3-4; they are not placeholder screens in this phase.
- Milestone 3 follows with mixer/routing, built-in synth, native/live effects, Ducktor,
  automation playback, the LV2 risk spike, golden C++ audio validation and WAV/AIFF export.
  Milestone 4 keeps recording/export extras and the full WebUI; Milestone 5 keeps LV2, MK3 and
  remaining controllers and release platforms. Full original music-making parity minus the
  FEATURE.md non-goals stays committed.
- Only MK2 hardware is a gate for now; MK3 and other controllers remain
  protocol/golden/code-complete without hardware claims.

## Consequences

- The roadmap order is now 2.5 controller core -> 3 DSP/export -> 4 recording/WebUI -> 5
  LV2/controllers/platforms. Plan 0121 carries a dated addendum pointing to plan 0169.
- The controller session gains live display/LED rendering and editing state before the mixer and
  synth exist; screens must be designed so later parameter pages extend the same state/router.
- The current read-only library page and preview proxy remain interim tooling during this phase.
- The owner's MK2 pass is required for the core workflows; replay and golden-frame tests carry the
  software contract.

## Alternatives

- Follow the original M3 -> M5 order unchanged: rejected because it delays the controller-first
  experience the product is defined by.
- Browser-first editing: rejected because the original and the brief make the controller the
  instrument and because the WebUI port belongs in Milestone 4.
- Full MK2 screen parity including mixer/synth/FX in one phase: rejected as too large and would
  require pulling the M3 DSP engine forward.
