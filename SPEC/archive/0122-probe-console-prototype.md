# 0122 - Probe console prototype

Status: done
Phase: prototype
Blocked by: none
Blocks: 0129, 0131, 0133, 0134
Plan: `SPEC/plans/0121-init-machinista-rust.md`
Prototype: `SPEC/html/probe.html`
Comments: none

## Scope

Write the visual spec for the Machinista hardware probe as one standalone HTML page. It is a
static document: no backend, no hardware, no JavaScript beyond what the template's shell injects.

- **Header:** product identity, "Milestone 0 - hardware spike", the probe command line, and a
  connection/status line (`probe-status`).
- **MK2 section (`probe-mk2`):** two 256x64 mono displays (`probe-mk2-left`, `probe-mk2-right`)
  showing the test card - `MACHINISTA RUST`, `MK2 OK`, a checkerboard and LEFT/RIGHT labels - a
  stream of sample control events (`probe-mk2-events`: button/encoder/pad/strip rows with time,
  kind, control, value), an LED legend (`probe-mk2-leds`: every named button, group and pad light),
  and the permission-error state (`probe-mk2-error`).
- **MK3 section (`probe-mk3`):** two 480x272 colour displays (`probe-mk3-left`, `probe-mk3-right`)
  with the test card, a sample event stream including the touch strip and three pedals
  (`probe-mk3-events`), the LED list (`probe-mk3-leds`) and the colour-role palette
  (`probe-mk3-palette`).
- **Help (`probe-help`):** the commands the page documents (`probe mk2 --info|--displays|--controls|--leds`,
  `probe mk3 --info|--frames`, `probe midi`) and a note that MK3 hardware is deferred.

The MK2 buffers are shown at 2x with `image-rendering: pixelated` (the real buffer is 256x64); the
MK3 screens are shown at 1x (480x272). All sample values are labelled as sample data.

Ids and their native mapping are in DESIGN.md section 3. No `data-proto` twin exists for the probe;
the id is the comment key.

## Acceptance tests

- `SPEC/html/probe.html` opens at `/__preview/prototype/probe` and is styled by
  `/static/tailwind.css`; no network font, CDN or backend call.
- Every id in DESIGN.md section 3 exists exactly once; the page has one `h1`.
- The MK2 screens are 256x64 buffers rendered at 2x; the MK3 screens are 480x272; no screen is
  stretched, blurred or anti-aliased.
- MK2 is pure 1-bit: no grey, no colour, no gradients. MK3 uses only the `current` palette and the
  role table; every role colour has a text label.
- The permission-error block names the hidraw node, the udev rule and the reload command, and says
  what to do next.
- The event log is readable at 320, 768 and 1280; no horizontal scroll; sample rows are marked.
- The design review records the screenshots and any accepted deviation in DESIGN.md section 8.

## Review

- Prototype: `/__preview/prototype/probe` (raw route; the shell's Prototype mapping lands in 0124).
- Checker (design-taste-frontend consistency, 1440): 5 FAIL, 14 WARN. The remaining findings are
  the protocol-page visual and product-photo checks; every one is recorded as an accepted deviation
  in `SPEC/DESIGN.md` section 8. The 1440/768/390 layouts have no horizontal overflow; the 1440
  screens sit exactly on the 900px grid.
- Images: `SPEC/assets/probe/mk2-{left,right}.png`, `mk3-{left,right}.png` and `info.png`.
