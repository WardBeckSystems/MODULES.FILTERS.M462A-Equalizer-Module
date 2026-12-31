# M462A Equalizer Module — plugin manual

The Ward-Beck M462A is a 1.6 inch wide console equaliser module on the RTO-144 edge connector: unity gain, −80 dBm
noise, +30 dBm maximum level, 4-126 op-amps. Its manuals and photographs date it 1974|7. This plugin is the M462A as a VST3 / CLAP plugin (and a standalone program) with its front panel: a fixed
LF section, a sweepable mid with Q, a fixed HF shelf and the op-amp front end as a saturation control. The signal path
is ported from the WBS VST suite; the panel follows the M462A photo.

## Install

Free. No key, no activation.

| Format | Linux | Windows | macOS |
|---|---|---|---|
| VST3 | `~/.vst3` | `C:\Program Files\Common Files\VST3` | `/Library/Audio/Plug-Ins/VST3` or `~/Library/Audio/Plug-Ins/VST3` |
| CLAP | `~/.clap` | `C:\Program Files\Common Files\CLAP` | `/Library/Audio/Plug-Ins/CLAP` or `~/Library/Audio/Plug-Ins/CLAP` |

Copy `wbs-m462a.vst3` and/or `wbs-m462a.clap` from the [releases](https://github.com/WardBeckSystems/MODULES.FILTERS.M462A-Equalizer-Module/releases/latest) into the folder, then rescan in the host.

Standalone: `wbs-m462a-standalone` opens the panel without a DAW. With no backend given it tries JACK first.
`--backend dummy` runs with no audio device at all; `--help` lists the backends, sample rate, period size and devices.

Build from source:

```bash
cargo xtask bundle wbs-m462a --release       # target/bundled/wbs-m462a.vst3 and wbs-m462a.clap
cargo run --release --features standalone --bin wbs-m462a-standalone
```

## The panel

![M462A panel, numbered](manual/panel.png)

The panel stands upright as in the console: WBS badge and model at the top, HF, MID, LF, OPAMP SAT downward, EQ IN at
the foot. The WBS logo bottom right opens ward-beck.ca.

## Controls

| # | Control | Range | Default | What it does |
|---|---|---|---|---|
| 1 | HF GAIN | −14 … +14 dB | 0.0 dB | High shelf boost / cut. At 0 dB the section is switched out of the path. |
| 2 | HF SHELF 10 kHz | in / out | in | Shelf turnover. In = 10 kHz (air, sparkle), out = 3 kHz (presence, bite). |
| 3 | MID FREQ | 200 Hz … 7 kHz | 1.2 kHz | Centre of the mid bell. |
| 4 | MID GAIN | −14 … +14 dB | 0.0 dB | Mid boost / cut. |
| 5 | MID Q | 0.6 … 2.5 | 1.20 | Mid bandwidth: 0.6 broad and musical, 2.5 narrow for a single resonance. |
| 6 | LF GAIN | −14 … +14 dB | 0.0 dB | LF boost / cut. |
| 7 | LF 150 Hz (50 / 150) | in / out | out | LF turnover. Out = 50 Hz (sub, rumble), in = 150 Hz (body, warmth). |
| 8 | LF SHELF | in / out | in | In = low shelf. Out = bell, Q 0.9, at the 50 / 150 frequency. |
| 9 | OPAMP SAT | 0 … 100 % | 20 % | Drive into the op-amp front end ahead of the EQ: unity at low level, rounding peaks off as it rises, plus a touch of second harmonic. 0 % = clean. |
| 10 | EQ IN | in / out | in | Out = straight through, sample for sample (no saturation either). |

## Pressed in

![M462A panel, buttons pressed in](manual/panel-pressed.png)

The 50 / 150 key is in: the LF section moves from 50 Hz to 150 Hz. SHELF, LF SHELF and EQ IN were already in.

## Signal flow

```mermaid
flowchart LR
  IN[input] --> EQ{EQ IN?}
  EQ -- out --> OUT[output]
  EQ -- in --> SAT[OPAMP SAT<br/>0 … 100 %] --> LF[LF shelf / bell<br/>50 or 150 Hz] --> MID[MID bell<br/>200 Hz … 7 kHz, Q 0.6 … 2.5] --> HF[HF shelf<br/>3 or 10 kHz] --> OUT
```

Each section is a biquad per channel. A section at 0 dB is skipped; the saturation is not.

## Operating tips

- Knobs: drag up / down to turn, Shift while dragging for fine, scroll for 1 % steps, double-click for the default.
- Push-buttons latch: a click toggles. Pressed in = on; the cap sits lower and darker.
- The engraved MID FREQ figures are a guide only: the knob's taper does not match them, and the pointer standing on
  a figure means a lower frequency than printed. Read the exact value in the host's parameter view.
- EQ IN with every gain at 0 dB is not a bypass while OPAMP SAT is above 0 %. Set it to 0 % for a clean EQ, or raise it
  on hot material for a softer top.
- LF SHELF out with 50 / 150 in gives a 150 Hz bell: thickens a voice or a snare without lifting the floor.
- Mid sweep: Q at 2.5, gain up, sweep to find a ring, then cut.

## In the Ward-Beck Audio Tap

The same DSP (`wbs-m462a` with `default-features = false`) runs as an insert in Ward-Beck-Plugin-Core's `inserts`
crate, id `M462A`. The Tap's `/api/inserts` and the XTM's FILTERS rack (paired with an M404) set it by name: `eq_in`,
`lf_gain_db`, `lf_150`, `lf_shelf`, `mid_hz`, `mid_q`, `mid_gain_db`, `hf_gain_db`, `hf_10k`, `drive_pct`, each checked
against the panel's range. Switching the insert off bypasses it. It has no meters.

## Check-in with the Audio Tap

While an instance is loaded in a DAW (Digital Audio Workstation), it tells a Ward-Beck Audio Tap on the same computer
that it is there: every 30 seconds it sends its model, name, format (VST3, CLAP or standalone), version and the name of
the host program to `http://127.0.0.1:8467/api/daw`. The XTM's M5212 DOWNLOADS module then lists it. Nothing leaves the
computer, no audio is sent, and with no Tap running nothing happens.

## Specifications

| | |
|---|---|
| Latency | 0 samples |
| Sample rates | any the host runs; filters recomputed on a rate change |
| Channels | stereo in / out, or mono in / out (the DSP itself takes up to 16) |
| Parameters | 10 (3 gain, mid frequency, mid Q, saturation, 4 switches) |
| Smoothing | none: coefficients change at the start of the next block |
| Formats | VST3, CLAP, standalone |
| Version | 26.12.30 |

## Troubleshooting

- **Sound changes with all gains at 0 dB.** That is OPAMP SAT (default 20 %). Turn it to 0 %.
- **No change in sound.** Check EQ IN is in, and that a gain knob is off 0 dB.
- **The host does not list it.** Check the bundle is in the VST3 / CLAP folder above, then rescan.
- **Standalone will not start on Linux.** Without a JACK server, run `wbs-m462a-standalone --backend dummy` (no audio) or pick another backend from `--help`.
- **Clicks while sweeping.** Parameters are not smoothed; sweep with the material stopped, or automate slowly.

Anthony Peter Kuzub — Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). Licensed under the Apache License 2.0; maintainer: i@like.audio
