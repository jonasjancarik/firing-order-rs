# firing-order

Pure Rust simulation of all 27 engine presets from
[Meenic's Firing Order](https://github.com/Meenic/firing-order/tree/1ac83c18551f7cf099feefebb1ff24f5e97ce1d9).
Copyright (c) 2026 Meenic. See [MIT licence](LICENSE).

The caller supplies RPM, pedal position and spark or fuel cut. The simulator
runs at 96 kHz and renders the exterior stereo microphone, including the
upstream reflections, automatic gain and limiter. The game supplies its own
drivetrain and road noise. Starter sequences, cabin and engine-bay microphones
and the terminal application are outside this port. Cargo builds need no
third-party dependencies or C++ compiler.

## Select a voice

```rust
use firing_order::{MixerEngine, Preset, PRESETS};

for p in PRESETS {
    println!("{} ({}–{} rpm)", p.name, p.idle, p.redline);
}
let preset = Preset::by_name("Air-cooled Flat-six").unwrap();
let mut voice = MixerEngine::with_preset(preset, 0);
let mut stereo = [[0.0; 2]; 441];
voice.hold(1800.0, 0.4, false);
voice.render(&mut stereo);
```

Use `Engine` for the upstream 48 kHz output and `MixerEngine` for
streaming 44.1 kHz. Both retain `new(seed)` for the original 1.9 TDI.
Construct and reset off the audio thread. The first construction of each
preset runs level calibration. Rendering retains filter state and writes
caller-owned buffers without allocations. Update controls with `hold`.
RPM is bounded to zero through the greater of 6000 or 125% of redline.
The pedal range is 0–1.

## Rust tests

Run from the clone root.

```sh
cargo test --release --manifest-path rust/Cargo.toml --all-targets
cargo clippy --manifest-path rust/Cargo.toml --all-targets -- -D warnings
```

Tests include per-second RMS against the C++ reference within 0.001 full
scale, 44.1 kHz reset and chunk independence for every preset, converter
response and timing, and the original 11-second TDI regression.

## Verify against C++

[Results and listening samples for all 27 presets](COMPARISON.md).
Run these commands in PowerShell with LLVM and Rust on PATH.

```powershell
clang++ -O2 -std=c++17 -Wall -Wextra rust/reference/render.cpp -o reference.exe
cargo run --release --manifest-path rust/Cargo.toml --example verify -- ./reference.exe
```

Append a quoted preset name to check just that engine. The checker feeds
identical controls to both engines and fails if any 16-bit channel sample
differs. WAV pairs are saved under `rust/target/comparison/`. For the
longer original TDI drive, run the following.

```powershell
cargo run --release --manifest-path rust/Cargo.toml --example drive | ./reference.exe
Get-FileHash tdi.wav,reference.wav
```

## Refresh the preset table

The checked-in Rust table contains the sound parameters from the pinned
upstream source. To regenerate it after an upstream change, run the following
and review the diff before rerunning verification.

```powershell
clang++ -O2 -std=c++17 -Wall -Wextra rust/reference/export.cpp -o export.exe
./export.exe | Set-Content -Encoding utf8 rust/src/presets.rs
rustfmt --edition 2024 rust/src/presets.rs
```
