use super::*;
const TAPS: usize = 47;
const LENGTHS: [f64; 4] = [0.0297, 0.0371, 0.0411, 0.0437];
pub struct Studio {
    fir: [f64; TAPS],
    history: [[f64; 4]; TAPS],
    pos: usize,
    ground: [Delay; 2],
    room: [Delay; 4],
    damp: [Pole; 4],
    dc: [Pole; 2],
    env: f64,
    gain: f64,
}
impl Studio {
    pub fn new() -> Self {
        // Blackman-windowed low-pass before 2:1 decimation.
        let mut fir = std::array::from_fn(|i| {
            let x = i as f64 - 23.;
            let h = if i == 23 {
                0.46
            } else {
                (PI * 0.46 * x).sin() / (PI * x)
            };
            h * (0.42 - 0.5 * (2. * PI * i as f64 / 46.).cos()
                + 0.08 * (4. * PI * i as f64 / 46.).cos())
        });
        let sum: f64 = fir.iter().sum();
        for h in &mut fir {
            *h /= sum;
        }
        Self {
            fir,
            history: [[0.; 4]; TAPS],
            pos: 0,
            ground: std::array::from_fn(|_| Delay::new(400.)),
            room: LENGTHS.map(|l| Delay::new(l * RATE as f64)),
            damp: [Pole::default(); 4],
            dc: [Pole::default(); 2],
            env: 0.,
            gain: 0.3,
        }
    }
    pub fn frame(&mut self, m: &mut Motor) -> [f32; 2] {
        for _ in 0..2 {
            self.history[self.pos] = m.step();
            self.pos = (self.pos + 1) % TAPS;
        }
        let mut channels = [0.; 4];
        for (i, h) in self.fir.iter().enumerate() {
            for (sum, sample) in channels.iter_mut().zip(self.history[(self.pos + i) % TAPS]) {
                *sum += h * sample;
            }
        }
        let [left, right, intake, mech] = channels;
        let mut out = [left, right].map(|v| v + 0.55 * intake + 0.8 * mech);
        for i in 0..2 {
            self.ground[i].push(out[i]);
            out[i] += 0.30 * self.ground[i].read([173., 191.][i]);
        }
        let f: [f64; 4] = std::array::from_fn(|i| {
            self.damp[i].lp(self.room[i].read(LENGTHS[i] * RATE as f64), coef(5200.)) * 0.80
        });
        let sum: f64 = f.iter().sum();
        for i in 0..4 {
            self.room[i].push(out[i & 1] * 0.5 + f[i] - 0.5 * sum);
        }
        let l = self.dc[0].hp(out[0] + 0.16 * (f[0] + f[2] - f[3]) * 1.4, coef(60.));
        let r = self.dc[1].hp(out[1] + 0.16 * (f[1] + f[3] - f[2]) * 1.4, coef(60.));
        let power = 0.5 * (l * l + r * r);
        self.env += if power > self.env { 0.0009 } else { 0.00010 } * (power - self.env);
        let gain = ((self.env.sqrt() + 1e-4) / 0.9).powf(-0.55) * 0.24;
        self.gain += 0.002 * (gain.min(1.6) - self.gain);
        [l, r].map(|v| {
            let x = v * (self.gain * 0.8 * 1.15);
            if x.abs() <= 0.6 {
                x as f32
            } else {
                (x.signum() * (0.6 + 0.38 * ((x.abs() - 0.6) / 0.38).tanh())) as f32
            }
        })
    }
}
