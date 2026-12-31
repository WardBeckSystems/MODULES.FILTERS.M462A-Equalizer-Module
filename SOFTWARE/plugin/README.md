# M462A Equalizer Module: plugin

The Ward-Beck M462A Equalizer Module (1974|7) as a **VST3 / CLAP plugin** with its front panel, and as
the DSP the **Ward-Beck Audio Tap** runs as an insert.

Manual: [MANUAL.md](MANUAL.md) — the panel, every control, signal flow. Tests: [TEST.md](TEST.md).

**Download** the VST3 / CLAP for Windows, macOS and Linux from this repo's [releases](https://github.com/WardBeckSystems/MODULES.FILTERS.M462A-Equalizer-Module/releases/latest). All Ward-Beck plugins: [Ward-Beck Plugin Core](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core#plugins).

| Control | Range | What it does |
|---|---|---|
| HF | ±14 dB | high shelf; SHELF in = 10 kHz, out = 3 kHz |
| MID FREQ / GAIN / Q | 200 Hz … 7 kHz, ±14 dB, Q 0.6 … 2.5 | sweepable mid bell |
| LF | ±14 dB | low section; 50 / 150 picks the turnover, LF SHELF in = shelf, out = bell |
| OPAMP SAT | 0 … 100 % | the 4-126 op-amp front end, rounding off as it is driven |
| EQ IN | in / out | out = straight through |

```bash
cargo xtask bundle wbs-m462a --release
cargo run --release --features standalone --bin wbs-m462a-standalone
cargo test --locked --no-default-features    # the DSP's tests, as the release runs them (all tests: TEST.md)
```

## Check-in with the Audio Tap

While an instance is loaded in a DAW (Digital Audio Workstation), it tells a Ward-Beck Audio Tap on the same computer
that it is there: every 30 seconds it sends its model, name, format (VST3, CLAP or standalone), version and the name of
the host program to `http://127.0.0.1:8467/api/daw`. The XTM's M5212 DOWNLOADS module then lists it. Nothing leaves the
computer, no audio is sent, and with no Tap running nothing happens.

**Sources.** Signal path ported from the WBS VST suite (`M462A_Channel_EQ`); panel positions from the suite's
layout, which follows the M462A photo (M462A.jpg) and the M436L recall drawing.

Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
