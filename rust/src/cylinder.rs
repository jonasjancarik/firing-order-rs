use super::*;
const GAS: f64 = 287.;
const GAMMA: f64 = 1.33;

pub struct Geometry {
    area: f64,
    crank: f64,
    rod: f64,
    clearance: f64,
    pub displacement: f64,
    throttle: f64,
    kind: Kind,
}
impl Geometry {
    pub fn new(p: &Preset) -> Self {
        let n = p.cylinders.len();
        let count = if p.kind == Kind::Rotary { n / 3 } else { n } as f64;
        let displacement = p.litres * 1e-3 / count;
        let bore = (4. * displacement * p.bore_stroke / PI).cbrt();
        let area = PI * bore * bore / 4.;
        let crank = displacement / area / 2.;
        let mut throttle = 0.085 * area * count * p.breath * (4. / count).max(1.).powf(0.7);
        if p.kind == Kind::TwoStroke {
            throttle *= 1.4;
        }
        Self {
            kind: p.kind,
            area,
            crank,
            rod: crank * 2. * p.rod_ratio,
            clearance: displacement / (p.compression - 1.),
            displacement,
            throttle,
        }
    }
    pub fn throttle(&self) -> f64 {
        self.throttle
    }
    fn volume(&self, degrees: f64) -> f64 {
        let a = degrees * PI / 180.;
        if self.kind == Kind::Rotary {
            return self.clearance + self.displacement * 0.5 * (1. - a.cos());
        }
        let s = self.crank * a.sin();
        self.clearance
            + self.area
                * (self.crank + self.rod
                    - self.crank * a.cos()
                    - (self.rod * self.rod - s * s).sqrt())
    }
}
fn opening(kind: Kind, a: f64, start: f64, end: f64) -> f64 {
    let u = (a - start) / (end - start);
    if u <= 0. || u >= 1. {
        return 0.;
    }
    let s = (PI * u).sin();
    if kind == Kind::FourStroke {
        s * s * (1.35 - 0.35 * s * s)
    } else {
        s.sqrt()
    }
}
// Signed mass flow (kg/s) and volume flow at the pipe (m³/s).
pub fn valve(p: f64, t: f64, v: f64, pipe_p: f64, pipe_t: f64, z: f64, area: f64) -> (f64, f64) {
    let pp = pipe_p.max(0.1 * ATM);
    let d = p - pp;
    let out = d >= 0.;
    let (up, down, temp) = if out { (p, pp, t) } else { (pp, p, pipe_t) };
    let rho = up / (GAS * temp);
    let ratio = (up / down).min(6.) * if out { pipe_t / t } else { 1. };
    let comp = GAMMA * p * DT / v;
    let impedance = if out {
        z * ratio + comp
    } else {
        z + comp * ratio
    };
    let k = 2. * area * area / rho;
    let u = (0.5 * (-k * impedance + (k * k * impedance * impedance + 4. * k * d.abs()).sqrt()))
        .min(0.67 * area * (GAS * temp).sqrt());
    if out {
        (u * rho, u * ratio)
    } else {
        (-u * (pp - z * u).max(0.1 * ATM) / (GAS * pipe_t), -u)
    }
}

pub struct Cylinder {
    fire: f64,
    trim: f64,
    v: f64,
    p: f64,
    t: f64,
    mass: f64,
    fresh: f64,
    back: f64,
    energy: f64,
    burnt: f64,
    start: f64,
    burning: bool,
    last: f64,
    runner: Pipe,
    pub header: usize,
    pub bank: usize,
    flow: f64,
    duration: f64,
    crankcase: f64,
    two: bool,
}
impl Cylinder {
    pub fn new(
        i: usize,
        g: &Geometry,
        rng: &mut Noise,
        p: &Preset,
        headers: &mut Vec<Header>,
    ) -> Self {
        let (fire, bank, len, header) = p.cylinders[i];
        let trim = 1. + 0.012 * rng.bipolar();
        let norm = if p.kind == Kind::Rotary {
            720. / 1080.
        } else {
            1.
        };
        let v = g.volume((p.cycle() - fire) * norm);
        let runner = Pipe::new(
            p.runner_len * (1. + 0.008 * rng.bipolar()),
            0.28 * g.area * p.breath,
            345.,
            1.19,
            6500.,
            1.,
            0.,
        );
        if header == headers.len() {
            let pipe = Pipe::new(
                len * (1. + 0.004 * rng.bipolar()),
                PI * p.header_dia * p.header_dia / 4.,
                575. * 1.06,
                0.4,
                14000.,
                0.985,
                p.steep,
            );
            headers.push(Header {
                pipe,
                bank,
                flow: 0.,
                last: 0.,
            });
        }
        Self {
            fire,
            trim,
            v,
            p: ATM,
            t: 400.,
            mass: ATM * v / (GAS * 400.),
            fresh: 0.,
            back: 0.,
            energy: 0.,
            burnt: 0.,
            start: 0.,
            burning: false,
            last: 0.,
            runner,
            header,
            bank,
            flow: 0.,
            duration: 62.,
            crankcase: ATM,
            two: p.kind == Kind::TwoStroke,
        }
    }
    fn arm(&mut self, s: &mut State, bank: &mut Bank) {
        let p = s.p;
        self.burning = false;
        let n = (s.rpm / p.redline).min(1.);
        if !p.diesel {
            let residual = 1. - (self.fresh / self.mass.max(1e-9)).clamp(0., 1.);
            let dil = ((residual - 0.16) / 0.40).clamp(0., 1.);
            let map = (s.plenum / ATM).clamp(0., 1.);
            let steady = 1. - 0.65 * map;
            let luck = s.rng.gaussian().clamp(-2.5, 2.5);
            let least = if p.plain_sound() { 0. } else { 1. - s.loose };
            let vary = if p.kind == Kind::Rotary {
                0.
            } else {
                0.14 * least
            };
            let mut eff = 1. - 0.45 * dil
                + (vary.max(p.burn_var * steady * 1.4) + 0.16 * dil + 0.10 * s.cold) * luck;
            let mut late = 0.;
            if s.cut || s.rng.unit() < (dil - 0.62) * 0.9 {
                bank.fuel += self.fresh * (0.25 + p.crackle);
                return;
            }
            s.rng.unit(); // upstream traction control draw, inactive in held mode
            if s.fuel_cut > 0. {
                let crackle = p.crackle * (1. - s.coasting).max(0.);
                if s.rng.unit() < crackle * 0.45 * s.fuel_cut {
                    late = 48. + 25. * s.rng.unit();
                    eff *= 0.95;
                } else if s.rng.unit() < s.fuel_cut {
                    bank.fuel += self.fresh * crackle * 0.6;
                    return;
                }
            }
            self.energy = self.fresh * 2.55e6 * eff.clamp(0.1, 1.25) * self.trim * s.idle_spark;
            let mut advance = 9. + 17. * n + 6. * (1. - map) - 6. * dil;
            if p.boost_bar > 0. {
                advance -= 5. * s.boost / (p.boost_bar * 1e5);
            }
            self.start = -advance + late - 7. * least * luck;
            self.duration =
                p.burn_dur * (1. + 0.55 * dil) * (1. + 0.08 * steady * s.rng.gaussian());
            self.burning = true;
            self.burnt = 0.;
            self.fresh *= 0.02;
            return;
        }
        if s.cut {
            return;
        }
        let full = self.fresh * 1.75e6;
        self.energy = full * s.throttle * (1. + p.burn_var * s.rng.gaussian()) * self.trim;
        if s.rpm > p.redline * 0.97 {
            self.energy *= ((p.redline * 1.03 - s.rpm) / (p.redline * 0.06)).clamp(0., 1.);
        }
        self.start = -9. - 7. * (s.rpm / p.redline).min(1.);
        self.burning = self.energy > 0.;
        self.burnt = 0.;
        self.fresh *= 1. - 0.9 * (self.energy / full.max(1e-9)).clamp(0., 1.);
    }
    fn burn(&mut self, phase: f64, throttle: f64, diesel: bool) -> f64 {
        if !self.burning || phase < self.start {
            return 0.;
        }
        let u = (phase - self.start) / self.duration;
        let x = if u >= 1. {
            self.burning = false;
            1.
        } else if !diesel {
            1. - (-6. * u * u * u).exp()
        } else {
            let p = (u / 0.085).clamp(0., 1.);
            let share = 0.34 - 0.20 * throttle;
            share * p * p * (3. - 2. * p) + (1. - share) * (1. - (-4.6 * u).exp())
        };
        let dq = self.energy * (x - self.burnt).max(0.);
        self.burnt = self.burnt.max(x);
        dq
    }
    fn exchange(&mut self, md: f64, t: f64, fresh: f64) {
        let dm = md * DT;
        if dm >= 0. {
            let f = (dm / self.mass).min(0.5);
            self.p -= GAMMA * GAS * self.t * dm / self.v;
            self.mass *= 1. - f;
            self.fresh =
                (self.fresh * (1. - f * if self.two { 0.3 } else { 1. })).min(self.mass * 0.97);
        } else {
            self.p -= GAMMA * GAS * t * dm / self.v;
            self.mass -= dm;
            self.fresh -= dm * fresh;
        }
        self.p = self.p.max(3000.);
        self.t = self.p * self.v / (self.mass * GAS);
    }
    fn intake_mass(&mut self, md: f64) {
        if md >= 0. {
            self.back += md * DT * (1. - self.fresh / self.mass);
            self.exchange(md, 315., 1.);
        } else {
            let burnt = self.back.min(-md * DT);
            self.back -= burnt;
            let mass = (-md * DT).max(1e-12);
            self.exchange(md, 315. + 250. * burnt / mass, 1. - burnt / mass);
        }
    }
    pub fn step(&mut self, g: &Geometry, s: &mut State, h: &mut Header, bank: &mut Bank) {
        let p = s.p;
        let mut a = s.theta - self.fire;
        if a < 0. {
            a += p.cycle();
        }
        if p.kind == Kind::Rotary {
            a *= 720. / 1080.;
        }
        let cycle = if self.two { 360. } else { 720. };
        let phase = if a > cycle / 2. { a - cycle } else { a };
        if self.last < -75. && phase >= -75. {
            self.arm(s, bank);
        }
        if p.pump && s.running > 0. && !s.calibration {
            if self.last < -14. && phase >= -14. {
                s.cam += s.running * self.trim * (0.8 + 0.3 * s.cam_noise.bipolar());
            }
            if self.last < 8. && phase >= 8. && self.burning {
                s.seat +=
                    s.running * (0.6 + 0.8 * s.throttle) * (1. + 0.25 * s.cam_noise.bipolar());
            }
        }
        if p.kind == Kind::FourStroke {
            let prev = if self.last < 0. {
                self.last + 720.
            } else {
                self.last
            };
            let n = 0.25 + s.rpm / p.redline;
            let loud = if p.diesel || p.propeller || p.plain {
                n * n
            } else {
                n * (1. + 0.2 * n)
            };
            if prev < p.ivc && a >= p.ivc {
                s.tick += loud * (0.7 + 0.5 * s.rng.unit());
            }
            if prev < p.evc && a >= p.evc && prev > 90. {
                s.tick += loud * (0.5 + 0.5 * s.rng.unit());
            }
        }
        self.last = phase;
        let v = g.volume(a);
        let cc = 2.5 * g.displacement - (v - g.clearance);
        if self.two {
            self.crankcase *= ((2.5 * g.displacement - (self.v - g.clearance)) / cc).powf(1.35);
        }
        let old = self.p;
        let r = (v - self.v) / v;
        self.p *= 1. - GAMMA * r + 0.5 * GAMMA * (GAMMA - 1.) * r * r;
        let mut heat = self.burn(phase, s.throttle, p.diesel);
        self.t = self.p * v / (self.mass * GAS);
        let transfer = 1500. * g.area * (0.25 + self.p * 4e-7) * (0.4 + s.omega * 2.2e-3);
        heat -= transfer * (self.t - 460.) * DT * 2.2;
        self.p = (self.p + (GAMMA - 1.) * heat / v).max(3000.);
        s.knock += self.p - old;
        self.v = v;

        let ex = 0.120 * g.area * p.breath;
        let area = if self.two {
            ex * 2.3 * opening(p.kind, a, p.evo, 360. - p.evo)
        } else {
            ex * opening(p.kind, a, p.evo, p.evc)
        };
        if area > 1e-9 {
            let pressure = ATM + 2. * h.pipe.b + h.pipe.z * (h.last - self.flow);
            let (md, u) = valve(self.p, self.t, self.v, pressure, 850., h.pipe.z, area);
            self.exchange(md, 850., 0.);
            self.flow = u * (1. + 0.04 * s.rush * p.ex_noise * s.rng.bipolar());
            h.flow += self.flow;
            s.ex_flow += md.max(0.) * DT * 6.;
        } else {
            self.flow = 0.;
        }
        let inlet = 0.155 * g.area * p.breath;
        let mut flow = 0.;
        if self.two {
            let area = inlet * 1.9 * opening(p.kind, a, p.ivo, 360. - p.ivo);
            if area > 1e-9 {
                let (md, _) = valve(
                    self.p,
                    self.t,
                    self.v,
                    self.crankcase,
                    330.,
                    GAMMA * self.crankcase * DT / cc,
                    area,
                );
                self.intake_mass(md);
                self.crankcase += GAMMA * GAS * 330. * md * DT / cc;
            }
            self.runner.arrive(1.);
            let pp = ATM + 2. * self.runner.b;
            if pp > self.crankcase {
                let (md, u) = valve(
                    self.crankcase,
                    330.,
                    cc,
                    pp,
                    305.,
                    self.runner.z,
                    inlet * 1.1,
                );
                self.crankcase -= GAMMA * GAS * 305. * md * DT / cc;
                flow = u;
            }
        } else {
            self.runner.arrive(1.);
            let area = inlet * opening(p.kind, a, p.ivo, p.ivc);
            if area > 1e-9 {
                let (md, u) = valve(
                    self.p,
                    self.t,
                    self.v,
                    ATM + 2. * self.runner.b,
                    315.,
                    self.runner.z,
                    area,
                );
                flow = u;
                self.intake_mass(md);
            }
        }
        let back = s.plenum - ATM - self.runner.f;
        s.runner_flow += (self.runner.f - back) * self.runner.y;
        self.runner.send(self.runner.b + self.runner.z * flow, back);
    }
}
