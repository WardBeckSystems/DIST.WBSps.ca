# SONIC Distortion — plugin manual

SONIC is the Ward-Beck distortion, made 2026|59 for the XTM EFFECTS bucket: one knob, MAGIC. It drives the signal
into a soft clipper and mixes that distortion in beside the clean signal, with the level held. It is not a copy of
an older module. This crate (`wbs-sonic`) is its VST3 / CLAP plugin and standalone app. The DSP is the same code the
Audio Tap and the XTM run (Ward-Beck-Plugin-Core `inserts/src/sonic.rs`).

## Install

Free. No key, no activation.

| OS | VST3 | CLAP |
|---|---|---|
| Linux | `~/.vst3/wbs-sonic.vst3` | `~/.clap/wbs-sonic.clap` |
| Windows | `C:\Program Files\Common Files\VST3\` | `C:\Program Files\Common Files\CLAP\` |
| macOS | `/Library/Audio/Plug-Ins/VST3/` or `~/Library/Audio/Plug-Ins/VST3/` | `/Library/Audio/Plug-Ins/CLAP/` or `~/Library/Audio/Plug-Ins/CLAP/` |

Build from this folder:

```bash
cargo xtask bundle wbs-sonic --release        # target/bundled/wbs-sonic.vst3 and wbs-sonic.clap
cargo run --release --features standalone --bin wbs-sonic-standalone -- --backend dummy
```

The standalone `wbs-sonic-standalone` shows the panel without a DAW. `--backend auto` (the default) uses JACK when it
is there and falls back to `dummy` (no audio in or out). On Linux `--backend alsa` with `--input-device` /
`--output-device` plays through ALSA; `--sample-rate` and `--period-size` (default 48000 / 512) apply to every backend
but JACK. `--help` lists the rest. In a WBSps.ca checkout, `python3 tools/build_plugins.py SONIC` builds, deploys into
`~/.vst3` / `~/.clap` and loads it in REAPER.

## The panel

![SONIC panel at default settings, numbered](manual/panel.png)

The panel stands upright as in the console: WBS and SONIC at the top, DISTORTION at the foot. The WBS logo bottom
right opens ward-beck.ca.

## Controls

| # | Control | Range | Default | What it does |
|---|---|---|---|---|
| 1 | MAGIC (knob) | 0.0 … 10.0 (0 … 1 inside) | 0.0 | Drive and mix in one. The drive is 1 + 39 × MAGIC (up to 40×, +32 dB) with a small bias (0.2 × MAGIC) for even as well as odd harmonics. The distortion is DC-blocked, low-passed at 7 kHz and added beside the clean signal at MAGIC, then the sum is scaled by 1 / (1 + MAGIC) so full scale in stays near full scale out. At 0 the audio is untouched. Low settings add warmth under the clean sound; high settings are mostly fuzz. Smoothed over 20 ms. |
| 2 | HEAT (amber lamp) | — | off | Lights while IN is in and the distortion being mixed in is above −60 dBFS (RMS per block). Dark at MAGIC 0 and in silence. |
| 3 | IN (red push) | in / out | in | The insert. Out: straight through, nothing processed. |

## Signal flow

```mermaid
flowchart LR
  X[input x] --> D["tanh(g·x + b) − tanh(b)<br/>g = 1 + 39·MAGIC, b = 0.2·MAGIC"]
  D --> DC[DC block 10 Hz] --> LP[low pass 7 kHz, one pole] --> M["× MAGIC"]
  X --> S((+))
  M --> S --> N["÷ (1 + MAGIC)"] --> Y[output]
  M -. RMS .-> H[HEAT lamp]
```

With IN out or MAGIC at 0 the whole chain is skipped.

## Operating tips

- Knobs: drag up / down; Shift while dragging for fine; the scroll wheel moves 1 %; double-click returns to the default.
- Push-buttons latch: click toggles; pressed in = on, the cap sits lower and darker.
- Because the clean signal always passes, SONIC never fully replaces the sound. For "all fuzz", turn MAGIC to 10: the
  clean part is then half the mix.
- The 7 kHz low pass keeps the distortion from fizzing; bright sources keep their own top end through the clean path.
- Quiet passages come up a lot: at low levels the clipper is nearly linear, so the added path carries the whole drive
  (at MAGIC 10 a very quiet signal leaves about 20× louder). Loud peaks stay near full scale. Expect SONIC to act as a
  compressor too, and mind the noise floor of quiet sources.

## In the Ward-Beck Audio Tap

The same DSP is in Ward-Beck-Plugin-Core `inserts` (module id `SONIC`, "Sonic Distortion"). The Audio Tap runs it as a
bucket module: `POST /api/racks {id: "SONIC", source, settings: {magic: 0…1, insert}}`, with meters `on` and `heat`. The
XTM shows it in the EFFECTS bucket (face `web/SONIC.ts`, label DISTORTION).

## Specifications

| | |
|---|---|
| Latency | 0 samples |
| Sample rates | any the host runs (the filters are computed from the rate) |
| Channels | stereo in / out, or mono in / out; each channel processed alone |
| Parameters | 2 (IN, MAGIC) |
| Formats | VST3, CLAP, standalone |
| IDs | CLAP `ca.ward-beck.sonic`; VST3 class `WBS-SONIC-Dist01` |
| Version | 26.12.9 |

## Troubleshooting

- **No change to the sound:** MAGIC is at 0.0 or IN is out. Both skip the processing.
- **HEAT never lights:** the same causes, or the input is below about −60 dBFS of added distortion (very quiet material
  at low MAGIC).
- **The host does not list it:** check the bundle is in the VST3 / CLAP folder above, then rescan plugins.
- **Linux standalone without sound:** with no JACK server, `auto` falls back to `dummy`. Start JACK, or run with
  `--backend alsa --output-device <name>` (an empty name lists the devices).
- **Hiss or hum comes up:** the drive lifts low-level noise with everything else (see the tips); gate or clean the
  source before SONIC.

Anthony Peter Kuzub — Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). Licensed under the Apache License 2.0; maintainer: i@like.audio
