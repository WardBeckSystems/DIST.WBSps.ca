# DIST.WBSps.ca — SONIC

Manual: [plugin/MANUAL.md](plugin/MANUAL.md) — the panel, every control, signal flow.

The Ward-Beck distortion module: one knob, **MAGIC**. It drives the signal into a soft clipper (up to +32 dB, a
touch of bias for even harmonics, low-passed at 7 kHz) and mixes that distortion in beside the clean signal, the level
held. At 0 the audio is untouched.

| part | where |
|---|---|
| face (XTM EFFECTS rack) | `web/SONIC.ts` |
| DSP (TAP, plugins, page) | Ward-Beck-Plugin-Core `inserts/src/sonic.rs` |
| VST3 / CLAP plugin | `plugin/` (`python3 tools/build_plugins.py SONIC` in WBSps.ca: build, deploy to ~/.vst3 + ~/.clap, load in REAPER) |
| TAP | `POST /api/racks {id: "SONIC", source, settings: {magic: 0…1, insert}}` |

Test procedure and link check: [TEST.md](TEST.md).

© 2016 Tony Kuzub. Ward-Beck Systems is a trademark. Licensed under the Apache License 2.0; maintainer: 1@like.audio
