# DIST.WBSps.ca — SONIC

The Ward-Beck distortion module: one knob, **MAGIC**. It drives the signal into a soft clipper (up to +32 dB, a
touch of bias for even harmonics, low-passed at 7 kHz) and mixes that distortion in beside the clean signal, the level
held. At 0 the audio is untouched.

| part | where |
|---|---|
| face (XTM EFFECTS rack) | `web/SONIC.ts` |
| DSP (TAP, plugins, page) | Ward-Beck-Plugin-Core `inserts/src/sonic.rs` |
| TAP | `POST /api/racks {id: "SONIC", source, settings: {magic: 0…1, insert}}` |

© 2016 Tony Kuzub. Ward-Beck Systems is a trademark. Usage and permissions: 1@like.audio
