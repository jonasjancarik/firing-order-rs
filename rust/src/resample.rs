//! Streaming 48 kHz to 44.1 kHz stereo output. The phase advances by
//! exactly 160/147 input frames per output frame, independent of block size.
use super::{Engine, PI, RATE};
// Start one full output step ahead so every 147-frame request consumes
// exactly 160 input frames, including the first request.
const PHASES: usize = 147;
const TAPS: usize = 128;
pub const MIX_RATE: u32 = 44100;

/// Causal Blackman-windowed sinc filter. Delay is 63 input frames (1.3125 ms).
pub struct MixerEngine {
    engine: Engine,
    kernels: Vec<[f64; TAPS]>,
    history: [[f32; 2]; TAPS],
    pos: usize,
    phase: usize,
}
impl MixerEngine {
    pub fn new(seed: u32) -> Self {
        Self::with_preset(super::Preset::by_name("1.9 TDI").unwrap(), seed)
    }
    pub fn with_preset(p: &'static super::Preset, seed: u32) -> Self {
        let kernels = (0..PHASES)
            .map(|p| {
                let mut taps = std::array::from_fn(|i| {
                    let x = i as f64 - 63. + p as f64 / PHASES as f64;
                    let cutoff = 2. * 20700. / RATE as f64;
                    let sinc = if x == 0. {
                        cutoff
                    } else {
                        (PI * cutoff * x).sin() / (PI * x)
                    };
                    let a = PI * x / 64.;
                    sinc * (0.42 + 0.5 * a.cos() + 0.08 * (2. * a).cos())
                });
                let sum: f64 = taps.iter().sum();
                for t in &mut taps {
                    *t /= sum;
                }
                taps
            })
            .collect();
        Self {
            engine: Engine::with_preset(p, seed),
            kernels,
            history: [[0.; 2]; TAPS],
            pos: 0,
            phase: 160,
        }
    }
    pub fn hold(&mut self, rpm: f64, gas: f64, cut: bool) {
        self.engine.hold(rpm, gas, cut);
    }
    /// Reset off the audio thread, including all samples from the previous voice.
    pub fn reset(&mut self) {
        self.engine.reset();
        self.history.fill([0.; 2]);
        self.pos = 0;
        self.phase = 160;
    }
    pub fn render(&mut self, out: &mut [[f32; 2]]) {
        for frame in out {
            while self.phase >= PHASES {
                self.phase -= PHASES;
                self.pos = self.pos.wrapping_sub(1) & (TAPS - 1);
                self.engine
                    .render(std::slice::from_mut(&mut self.history[self.pos]));
            }
            let mut acc = [0.; 2];
            for (i, k) in self.kernels[self.phase].iter().enumerate() {
                let [l, r] = self.history[(self.pos + i) & (TAPS - 1)];
                acc[0] += l as f64 * k;
                acc[1] += r as f64 * k;
            }
            *frame = acc.map(|v| v as f32);
            self.phase += 160;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn passband_and_alias_rejection() {
        let synth = MixerEngine::new(0);
        for taps in &synth.kernels {
            for hz in [0., 1000., 18000., 22050., 23500.] {
                let (mut re, mut im) = (0., 0.);
                for (i, k) in taps.iter().enumerate() {
                    let a = 2. * PI * hz * i as f64 / RATE as f64;
                    re += k * a.cos();
                    im += k * a.sin();
                }
                let magnitude = re.hypot(im);
                if hz >= 22050. {
                    assert!(magnitude < 0.001, "{hz}: {magnitude}");
                } else {
                    assert!((1. - magnitude).abs() < 0.001);
                }
            }
        }
    }
    #[test]
    fn exact_ratio_and_block_boundaries() {
        let mut synth = MixerEngine::new(7);
        synth.hold(2400., 0.6, false);
        let mut expected = vec![[0.; 2]; 147 * 100];
        synth.render(&mut expected);
        assert_eq!(synth.phase, 160);
        assert_eq!(synth.pos, (TAPS - 16000 % TAPS) % TAPS);
        synth.reset();
        synth.hold(2400., 0.6, false);
        let mut actual = vec![[0.; 2]; expected.len()];
        for chunk in actual.chunks_mut(113) {
            synth.render(chunk);
        }
        assert_eq!(actual, expected);
    }
}
