# DIST.WBSps.ca: M459S SONIC

The M459S SONIC is the Ward-Beck distortion module. It has one knob: **MAGIC**. It is a new module, not a copy of an
older one. Its number comes from the M459 Effects Switcher family.

- The XTM shows two M459S modules in the REVERB bucket (**EFFECTS → REVERB**).
- The Audio Tap runs it as an insert (`/api/racks`).
- `plugin/` builds it as a VST3 / CLAP plugin.
- The user asked for it (user, 2026-12-09: "another effect called Sonic. This is a distortion plugin that has one
  knob called Magic that just takes the signal and distorts it and mixes in the distortion"; "this module to be
  DIST.WBSps.ca").

MAGIC drives the signal into a soft clipper (max. +32 dB, with a small bias for even harmonics, low-pass at 7 kHz).
It mixes this distortion in with the clean signal, and keeps the level. At 0, the audio does not change.

The number on the face is M459S. The insert id, its flows and its settings keep the name `SONIC`.

Manual of the plugin: [plugin/MANUAL.md](plugin/MANUAL.md) (the panel, each control, the signal flow).

## Controls

| Control | What it does |
|---|---|
| MAGIC | The drive and the level of the distortion mixed in (0 … 10). |
| HEAT | The amber lamp. It is lit while the distortion mixed in is above −60 dBFS. |
| IN | The red key. Puts the module in or out. A new module starts with IN pushed in. |
| RECEIVER | Push the bottom screw to open it. Picks the MXL flow that the module takes. |
| Masking tape | A name on the module (the REVERB bucket keeps it). |

## Build with it

The DSP is the crate `wbs-inserts` (Ward-Beck-Plugin-Core, `inserts/src/sonic.rs`). Add it to `Cargo.toml`:

```toml
wbs-inserts = { git = "https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core" }
serde_json = "1"
```

This example is a test of the plugin crate ([plugin/src/lib.rs](plugin/src/lib.rs)):

```rust
use wbs_inserts::{sonic::Sonic, Dsp};

let mut sonic = Sonic::new();
sonic.set_magic(0.5); // MAGIC 5 on the face
let mut left = vec![0.5f32; 480];
let mut right = left.clone();
sonic.process(48_000, &mut [&mut left, &mut right]); // in place, one slice for each channel
assert!(Sonic::heat_lit(true, sonic.heat())); // the HEAT lamp
```

Test it: `cargo test --no-default-features` in `plugin/`.

## Reuse it

- **In Rust:** the crate above. It has no I/O and no threads. The latency is 0 samples.
- **In the Audio Tap or the XTM:** the insert id is `SONIC` (a second copy: `SONIC.2`).
- **In a DAW:** the VST3 / CLAP plugin in `plugin/`.
- **The face:** `SONIC` from `web/SONIC.ts` is data (an `InsertFace`). The XTM's `InsertRack` draws it.

## API

```
POST /api/racks    {id: "SONIC", source, settings: {magic: 0…1, insert}}
GET  /api/racks    {modules, racks}
```

## Files

| File | Job |
|---|---|
| `web/SONIC.ts` | The XTM face. The REVERB bucket gets it through the shell (`src/modules/fx-faces.ts`). |
| `plugin/src/lib.rs` | The VST3 / CLAP plugin: parameters, process, ids |
| `plugin/src/editor.rs` | The panel of the plugin (egui) |
| `plugin/src/bin/standalone.rs` | The plugin as a standalone app (feature `standalone`) |
| `plugin/xtask/src/main.rs` | `cargo xtask bundle wbs-sonic --release` |
| `test/module-test.json` | The view, the models and the API keys that `tools/module-test.mjs` checks |

The DSP is Ward-Beck-Plugin-Core `inserts/src/sonic.rs`. The Tap, the plugins and the page use the same DSP.

To build the plugin, deploy it to `~/.vst3` and `~/.clap`, and load it in REAPER: `python3 tools/build_plugins.py
SONIC` in WBSps.ca.

Test procedure and link check: [TEST.md](TEST.md).

## Licence

Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
