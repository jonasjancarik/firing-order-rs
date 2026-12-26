# Firing Order RS

A pure Rust engine sound library for games and simulators. **[Meenic](https://github.com/Meenic) created [Firing Order](https://github.com/Meenic/firing-order)**, the original C++ simulator. This independent fork ports Meenic’s engine models, all 27 presets and the exterior stereo microphone to Rust.

Supply RPM, throttle and a spark or fuel cut. The library simulates combustion, intake and exhaust pressure waves at 96 kHz and renders stereo audio at 48 or 44.1 kHz. It needs no recordings, third-party crates or C++ compiler.

## Use it

Add the Git dependency to your `Cargo.toml`. The library lives in [rust/](rust/).

```toml
[dependencies]
firing-order = { git = "https://github.com/jonasjancarik/firing-order-rs.git" }
```

```rust
use firing_order::{Engine, Preset};

let preset = Preset::by_name("Muscle V8").unwrap();
let mut engine = Engine::with_preset(preset, 0);
let mut stereo = [[0.0; 2]; 480];

// Render 10 ms at 48 kHz, holding 2,400 RPM at half throttle.
engine.hold(2400.0, 0.5, false);
engine.render(&mut stereo);
```

Construct the engine off the audio thread. Call `hold` when the controls change and `render` for each output buffer. Use `MixerEngine` for 44.1 kHz. See the [crate guide](rust/README.md) for preset selection, tests and WAV export.

The host controls the drivetrain. For the original terminal dashboard, gearbox, starter and other microphone positions, see [Meenic’s release guide](https://github.com/Meenic/firing-order/blob/1ac83c18551f7cf099feefebb1ff24f5e97ce1d9/README.md).

## Reference results

All 27 presets matched the C++ reference sample for sample in five-second exterior stereo tests on Windows x64 at 48 kHz, 16-bit PCM. The [comparison report](rust/COMPARISON.md) lists the controls and WAV hashes. The Rust resampler has separate tests.

## Upstream history

The first Rust commit is a direct child of [Meenic’s v1.3.0 release commit `1ac83c1`](https://github.com/Meenic/firing-order/commit/1ac83c18551f7cf099feefebb1ff24f5e97ce1d9). The original C++ source remains in the repository as the reference implementation.

[`rust/UPSTREAM_REV`](rust/UPSTREAM_REV) tracks the last upstream revision verified against Rust. To review subsequent changes in PowerShell, run these commands from the repository root with `upstream` pointing to `https://github.com/Meenic/firing-order.git`.

```powershell
git fetch upstream main
$base = (Get-Content rust/UPSTREAM_REV -Raw).Trim()
git log --oneline "$base..upstream/main"
git diff $base upstream/main -- firing-order.cpp
```

After incorporating upstream changes, [refresh the preset table and repeat the reference checks](rust/README.md#refresh-the-preset-table). Advance the revision file only after verifying the updated port.

## Licence

[MIT](LICENSE). Original Firing Order copyright © 2026 Meenic.
