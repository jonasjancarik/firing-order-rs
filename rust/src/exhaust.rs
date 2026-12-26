use super::*;
pub struct Header {
    pub pipe: Pipe,
    pub bank: usize,
    pub flow: f64,
    pub last: f64,
}
pub struct Bank {
    pipes: Vec<Pipe>,
    pan: [f64; 2],
    tip: Pole,
    noise: Pole,
    bass: Pole,
    air: Pole,
    flow: f64,
    pub fuel: f64,
    env: f64,
    tail: f64,
    amp: f64,
    rise: f64,
    tau: f64,
    junction: f64,
    incoming: f64,
}
impl Bank {
    pub fn new(p: &Preset, i: usize, count: usize) -> Self {
        let pan = if count == 1 {
            0.
        } else {
            (2. * i as f64 / (count - 1) as f64 - 1.) * 0.55
        };
        let angle = (pan + 1.) * PI / 4.;
        let pipes = p
            .pipes
            .iter()
            .map(|&(l, d, hz, gain)| {
                Pipe::new(
                    l * (1. + 0.035 * i as f64 / count as f64),
                    PI * d * d / 4.,
                    575. * 0.95,
                    0.4,
                    hz,
                    gain,
                    p.steep,
                )
            })
            .collect();
        let z = Pole::default();
        Self {
            pipes,
            pan: [angle.cos(), angle.sin()],
            tip: z,
            noise: z,
            bass: z,
            air: z,
            flow: 0.,
            fuel: 0.,
            env: 0.,
            tail: 0.,
            amp: 0.,
            rise: 0.,
            tau: 0.002,
            junction: 0.,
            incoming: 0.,
        }
    }
    pub fn arrive(&mut self, speed: f64) {
        for p in &mut self.pipes {
            p.arrive(speed);
        }
    }
    fn afterfire(&mut self, s: &mut State, heat: f64, unit: f64) -> f64 {
        let p = s.p;
        self.fuel -= self.fuel * DT * (1.6 + 40. * p.catalyst);
        if self.env < 0.02 {
            let f = self.fuel / unit;
            if f > 0.15 && heat > 0.12 && s.rng.unit() < DT * f.min(6.) * 7. * (0.15 + p.crackle) {
                self.amp = f.min(4.) * (0.25 + s.rng.unit()) * unit * 55000.;
                self.env = 1.;
                self.tail = 1.;
                self.rise = 0.;
                self.tau = 0.0010 + 0.0022 * s.rng.unit();
                self.fuel *= 0.35;
            }
        }
        if self.tail <= 1e-4 {
            return 0.;
        }
        self.env -= self.env * DT / self.tau;
        self.tail -= self.tail * DT / (self.tau * 4.);
        self.rise += (1. - self.rise) * DT / 0.00012;
        let swell = (self.env - 0.25 * self.tail) * self.rise;
        (self.amp * 1.25 * swell).clamp(-0.25, 0.60)
            * (1. + 0.5 * s.rng.bipolar())
            * if p.plain_sound() || p.kind == Kind::Rotary {
                1.
            } else {
                (s.rpm / p.idle - 1.).clamp(0.3, 1.)
            }
    }
}
impl Motor {
    pub(super) fn tailpipe(&mut self) -> [f64; 2] {
        let s = &mut self.s;
        let p = s.p;
        s.ex_flow -= s.ex_flow * DT * 6.;
        let pull = (s.ex_flow / (self.flow_ref / 0.42 * 0.7 * (1. + p.boost_bar))).clamp(0., 1.);
        let load = if p.plain_sound() { 1. } else { pull };
        if !p.plain_sound() {
            s.loose += (p.bare * (2. * pull - 1.).clamp(0., 1.) - s.loose) * DT / 0.4;
        }
        s.ease = if p.plain_sound() || p.diesel { 0. } else { 1. };
        let least = 0.20 + 0.24;
        self.calm += (least + (1. - least) * load * load - self.calm) * DT / 0.15;
        s.rush = load + s.ease * (self.calm - load);
        if p.pump && !s.calibration {
            s.rush += s.running * (0.09 + 0.59 * pull - s.rush);
        }
        let bright = coef(1200.) + (coef(3200.) - coef(1200.)) * s.rush;
        let held = (0.12 - 0.064 * s.ease) * (1. - load);
        let burble = 1. + s.ease * (1. - load) * (1. - load);
        for (i, b) in self.banks.iter_mut().enumerate() {
            let first = &b.pipes[0];
            let mut num = first.y * first.b;
            let mut den = first.y;
            for h in self.headers.iter().filter(|h| h.bank == i) {
                num += h.pipe.y * h.pipe.f;
                den += h.pipe.y;
            }
            b.junction = (2. * num + b.afterfire(s, self.heat, self.g.displacement * 1.2)) / den;
            b.incoming = b.junction - b.pipes[0].b;
        }
        for h in &mut self.headers {
            let pipe = &mut h.pipe;
            pipe.send(
                pipe.b + pipe.z * h.flow,
                self.banks[h.bank].junction - pipe.f,
            );
            h.last = h.flow;
        }
        // Resolve each junction across all banks before propagating the crossover.
        let last = p.pipes.len() - 1;
        for i in 0..last {
            let mut avg = 0.;
            for b in &mut self.banks {
                let a = &b.pipes[i];
                let z = &b.pipes[i + 1];
                b.junction = 2. * (a.y * a.f + z.y * z.b) / (a.y + z.y);
                avg += b.junction;
            }
            avg /= self.banks.len() as f64;
            let mix = if i as i32 == p.cross_after {
                p.cross_mix
            } else {
                0.
            };
            for b in &mut self.banks {
                let pressure = b.junction + mix * (avg - b.junction);
                let next = pressure - b.pipes[i + 1].b;
                let a = &mut b.pipes[i];
                a.send(b.incoming, pressure - a.f);
                b.incoming = next;
            }
        }
        let mut out = [0.; 2];
        let cutoff = (0.18 * 575. / (p.pipes[last].1 / 2.)).clamp(800., 9000.);
        for b in &mut self.banks {
            let pipe = &mut b.pipes[last];
            let low = b.tip.lp(pipe.f, coef(cutoff));
            let back = -low * 0.88;
            let mut rad = (pipe.f - low) * burble + (0.12 - held) * low;
            let flow = (pipe.f - back).abs();
            b.flow += (flow - b.flow) * DT * 6.;
            let gust = 0.8 * s.ease * (1. - load);
            let puff = 1. - gust + gust * (flow / (b.flow + 1e-9)).min(4.);
            let mut noise = b.bass.hp(b.noise.lp(s.rng.bipolar(), bright), coef(260.));
            noise *= flow * puff * 0.022 * s.rush * p.ex_noise;
            let inside = s.inside();
            rad += noise * (1. - inside);
            pipe.send(b.incoming + noise * inside / burble, back);
            rad = b.air.lp(rad, coef(p.air_hz));
            out[0] += rad * b.pan[0];
            out[1] += rad * b.pan[1];
        }
        out
    }
}
