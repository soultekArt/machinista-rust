# Third-party notices

This repository is distributed as a combined work under **GPL-3.0-or-later** (see `LICENSE`).

## Original Machinista

The Rust rewrite is a derivative of Machinista, licensed GPL-3.0-or-later.

- Source: <https://github.com/photogeen/machinista>
- Licence: GNU General Public License, version 3 or later.
- The original checkout is used read-only as the protocol and DSP oracle; it is not part of this
  repository's build.

## Template code

The web review harness and the template scaffolding in `crates/web`, `crates/shared`, `scripts/`,
`SPEC/` and the skills are used under the MIT License:

```
MIT License

Copyright (c) 2026 soultekArt

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## Vendored skills and assets

- `design-taste-frontend` is vendored from `Leonxlnx/taste-skill`, MIT; its `LICENSE` sits beside it.
- The `mattpocock/` engineering skills are vendored from `mattpocock/skills`, MIT; the upstream
  licence and README sit in `.agents/skills/mattpocock/`.
- The probe test-card images in `SPEC/assets/probe/` were generated for this project from the
  DESIGN.md palette and protocol facts; they contain no third-party artwork.

Source for the GPL work is this repository. Modified versions must keep the GPL notices and this
file.
