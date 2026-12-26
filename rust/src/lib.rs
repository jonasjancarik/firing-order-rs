//! Held-speed engine simulation, ported from Meenic's Firing Order (MIT).
#![forbid(unsafe_code)]
mod cylinder;
mod spec;
use spec::{Blown, Kind, Valve};
pub use spec::{PRESETS, Preset};
mod exhaust;
use exhaust::{Bank, Header};
mod effects;
use effects::Effects;
mod resample;
pub use resample::{MIX_RATE, MixerEngine};
mod dsp;
mod studio;
use cylinder::{Cylinder, Geometry, valve};
use dsp::*;
use std::f64::consts::PI;
use studio::Studio;
pub const RATE: u32 = 48000;
const SR: f64 = 96000.;
const DT: f64 = 1. / SR;
const ATM: f64 = 101325.;

struct State {
    p: &'static Preset,
    boost: f64,
    loose: f64,
    ease: f64,
    cold: f64,
    idle_spark: f64,
    idle_air: f64,
    fuel_cut: f64,
    coasting: f64,
    overrun: bool,
    rpm: f64,
    omega: f64,
    theta: f64,
    throttle: f64,
    cut: bool,
    calibration: bool,
    rng: Noise,
    cam_noise: Noise,
    cam: f64,
    seat: f64,
    tick: f64,
    running: f64,
    knock: f64,
    plenum: f64,
    runner_flow: f64,
    ex_flow: f64,
    rush: f64,
}

impl State {
    fn inside(&self) -> f64 {
        if self.calibration || self.p.plain_sound() {
            0.
        } else {
            self.ease * (1. - self.loose)
        }
    }
}
struct Motor {
    g: Geometry,
    s: State,
    cyl: Vec<Cylinder>,
    headers: Vec<Header>,
    banks: Vec<Bank>,
    duct: Pipe,
    effects: Effects,
    calm: f64,
    flow_ref: f64,
    hush: f64,
    rate: f64,
    last_rpm: f64,
    pedal: f64,
    filtered: f64,
    turbo: f64,
    heat: f64,
    duct_tip: Pole,
    hiss: Pole,
    block: [Band; 3],
    head: Band,
    needle: Band,
    tick: Pole,
    knock: Pole,
    mech: Pole,
    gains: [f64; 3],
}
impl Motor {
    fn new(p: &'static Preset, seed: u32) -> Self {
        let g = Geometry::new(p);
        let factor = seed.wrapping_mul(2).wrapping_add(1);
        let mut rng = Noise(0x9e3779b9_u32.wrapping_mul(factor));
        let mut headers = Vec::new();
        let cyl = (0..p.cylinders.len())
            .map(|i| Cylinder::new(i, &g, &mut rng, p, &mut headers))
            .collect();
        let count = headers.iter().map(|h| h.bank + 1).max().unwrap();
        let banks = (0..count).map(|i| Bank::new(p, i, count)).collect();
        let duct = Pipe::new(p.duct_len, g.throttle() * 1.7, 345., 1.19, 7000., 0.97, 0.);
        let s = State {
            p,
            boost: 0.,
            loose: if p.plain { 1. } else { 0. },
            ease: 1.,
            cold: 1.,
            idle_spark: 1.,
            idle_air: 0.,
            fuel_cut: 0.,
            coasting: 0.,
            overrun: false,
            rpm: 0.,
            omega: 0.,
            theta: 0.,
            throttle: 0.,
            cut: false,
            calibration: false,
            rng,
            cam_noise: Noise(0x94ac3721_u32.wrapping_mul(factor)),
            cam: 0.,
            seat: 0.,
            tick: 0.,
            running: 0.,
            knock: 0.,
            plenum: ATM,
            runner_flow: 0.,
            ex_flow: 0.,
            rush: 0.,
        };

        let z = Pole::default();
        let shown = p.litres * if p.kind == Kind::Rotary { 2. } else { 1. };
        let per_cycle = if p.kind == Kind::TwoStroke { 2. } else { 1. };
        let flow_ref = shown * 1e-3 * per_cycle * 1.1 * p.redline / 120. * 0.42;
        Self {
            g,
            s,
            cyl,
            headers,
            banks,
            duct,
            effects: Effects::new(),
            calm: if p.plain_sound() { 1. } else { 0.2 },
            flow_ref,
            hush: 1.,
            rate: 0.,
            last_rpm: 0.,
            pedal: 0.,
            filtered: 0.,
            turbo: 0.,
            heat: 0.4,
            duct_tip: z,
            hiss: z,
            block: [
                Band::new(p.block[0], 2.2),
                Band::new(p.block[1], 3.),
                Band::new(p.block[2], 3.),
            ],
            head: Band::new(690., 1.1),
            needle: Band::new(2150., 1.4),
            tick: z,
            knock: z,
            mech: z,
            gains: [1.; 3],
        }
    }
    fn hold(&mut self, rpm: f64, gas: f64, cut: bool) {
        self.s.omega = rpm * 2. * PI / 60.;
        self.s.rpm = self.s.omega * 60. / (2. * PI);
        self.pedal = gas;
        self.s.cut = cut;
    }

    fn controls(&mut self) {
        let s = &mut self.s;
        let p = s.p;
        s.cold += -s.cold * DT / 3.5;
        self.filtered += coef(if self.pedal > self.filtered {
            25.
        } else if p.shift_time < 0.1 {
            18.
        } else {
            11.
        }) * (self.pedal - self.filtered);
        let err = ((p.idle - s.rpm) / p.idle).clamp(-1., 1.);
        self.rate += ((s.rpm - self.last_rpm) / (DT * p.idle) - self.rate) * DT * 12.;
        self.last_rpm = s.rpm;
        if p.diesel {
            s.throttle = self.filtered.max((0.02 + 0.30 * err).clamp(0., 0.5));
        } else {
            s.throttle = self.filtered.clamp(0., 1.);
            s.idle_air = (0.02 + 0.012 * err - 0.002 * self.rate).clamp(0., 0.12);
        }
        s.idle_spark = if s.rpm < p.idle * 1.5 && s.throttle < 0.05 {
            (1. + 2.5 * err).clamp(0.45, 1.25)
        } else {
            1.
        };
        s.overrun = self.pedal < 0.02
            && self.filtered < 0.08
            && !p.diesel
            && s.rpm > p.idle * if s.overrun { 1.5 } else { 2. };
        s.fuel_cut = (s.fuel_cut
            + DT * if s.overrun {
                7.
            } else if self.pedal > 0.02 {
                -40.
            } else {
                -4.
            })
        .clamp(0., 1.);
        s.coasting = if !p.plain_sound() && (s.overrun || s.fuel_cut > 0.) {
            s.coasting + DT
        } else {
            0.
        };
        let drive = (s.ex_flow / self.flow_ref).clamp(0., 1.6);
        match p.blown {
            Blown::Turbo => {
                let target = (drive.powf(0.8) * (0.25 + 0.75 * s.throttle)).min(1.);
                let tau = if target > self.turbo { 0.55 } else { 0.85 } * p.spool;
                self.turbo += (target - self.turbo) * DT / tau;
                s.boost = p.boost_bar * 1e5 * self.turbo * self.turbo;
                self.effects.valve(s, self.filtered, &mut self.turbo);
            }
            Blown::Roots => {
                let x = (s.throttle * 1.3).clamp(0., 1.);
                s.boost = p.boost_bar
                    * 1e5
                    * (x * x * (3. - 2. * x))
                    * (s.rpm / p.redline * 1.8).clamp(0., 1.);
            }
            Blown::None => {}
        }
        self.heat += (drive.min(1.) - self.heat) * DT * 1.2;
    }
    fn step(&mut self) -> [f64; 4] {
        self.controls();
        let s = &mut self.s;
        let p = s.p;
        s.theta += s.omega * DT * (180. / PI);
        if s.theta >= p.cycle() {
            s.theta -= p.cycle();
        }
        let speed = 0.86 + 0.18 * self.heat;
        for h in &mut self.headers {
            h.pipe.arrive(speed);
            h.flow = 0.;
        }
        for b in &mut self.banks {
            b.arrive(speed);
        }
        s.knock = 0.;
        s.runner_flow = 0.;
        for c in &mut self.cyl {
            c.step(
                &self.g,
                s,
                &mut self.headers[c.header],
                &mut self.banks[c.bank],
            );
        }
        if p.pump {
            s.running += (1. - s.running) * DT * 24.;
        }
        let mut intake = self.intake();
        let mut ex = self.tailpipe();
        if p.flap {
            ex = [self.effects.flap(&mut self.s); 2];
        }
        let mech = self.mechanical();
        let s = &mut self.s;
        if !s.calibration && !p.propeller {
            s.rng.unit();
        } // road signal omitted
        self.hush += ((if s.overrun && !p.plain_sound() {
            0.3
        } else {
            1.
        }) - self.hush)
            * DT
            * if self.filtered > 0.05 { 30. } else { 2. };
        let gain = self.hush * self.gains[0] * if s.calibration { 1. } else { p.ex_level };
        ex[0] *= gain;
        ex[1] *= gain;
        if !s.calibration {
            intake = intake * self.gains[1] * p.in_level + self.effects.blower(s, self.turbo);
            if p.propeller {
                let prop = self.effects.prop(s);
                ex[0] += prop;
                ex[1] += prop;
            }
        }
        [ex[0], ex[1], intake, mech]
    }
    fn intake(&mut self) -> f64 {
        let s = &mut self.s;
        let d = &mut self.duct;
        d.arrive(1.);
        let p = s.p;
        let area = self.g.throttle();
        let open = if p.diesel {
            1.
        } else {
            (0.0004 + s.idle_air + s.throttle.powf(1.7)).min(1.)
        };
        let volume = p.plenum * 1e-3;
        let pressure = ATM + s.boost + 2. * d.b;
        let (md, u) = valve(s.plenum, 320., volume, pressure, 310., d.z, area * open);
        let up = if md >= 0. { s.plenum } else { pressure };
        s.plenum +=
            1.4 * DT / volume * (s.runner_flow * s.plenum - md / up.max(1e-3) * 287. * 312. * up);
        if s.omega < 5. {
            s.plenum += (ATM - s.plenum) * DT * 3.;
        }
        s.plenum = s.plenum.clamp(0.12 * ATM, 6. * ATM);
        let a = coef(1200.) + (coef(3500.) - coef(1200.)) * s.rush;
        let hiss = self.hiss.lp(s.rng.bipolar(), a)
            * u.abs()
            * d.z
            * 0.05
            * s.rush
            * if s.calibration { 1. } else { p.intake_hiss };
        let back = -self.duct_tip.lp(
            d.f,
            coef((0.18 * 345. / (area * 1.7 / PI).sqrt()).clamp(500., 6000.)),
        ) * 0.96;
        let inside = s.inside();
        d.send(d.b + d.z * u + hiss * inside, back);
        d.f + back + hiss * (1. - inside)
    }
    fn mechanical(&mut self) -> f64 {
        let s = &mut self.s;
        let p = s.p;
        let mut k = self.knock.hp(s.knock, coef(700.)) * 2.2e-4;
        let mut low = 1.;
        let mut ring = 0.;
        if p.diesel && !p.plain_sound() {
            let top = 0.7 * p.redline;
            low = 1.
                + ((top / s.rpm.max(0.9 * p.idle)).max(1.) - 1.)
                    * (1. - s.ease * (0.2 + 0.8 * self.filtered));
            let f = ((low - 1.) / (top / p.idle - 1.)).clamp(0., 1.);

            let e = &mut self.effects;
            e.ringing = (e.ringing * (1. - DT / 0.014)).max(k.abs());
            k *= 1. + 3. * f;
            ring = e
                .ring2
                .lp(e.ring1.lp(s.rng.bipolar(), coef(1000.)), coef(1000.))
                * e.ringing
                * 3.
                * f
                * (1. + 3. * f)
                * low;
        }
        let x = (k + self.tick.lp(s.tick * (0.6 + s.rng.bipolar()), coef(5500.)) * 2.) * low;
        s.rng.unit();
        s.tick -= s.tick * DT * 2600.;
        let y =
            ring + self.block[0].run(x) * 1.2 + self.block[1].run(x) + self.block[2].run(x) * 0.8;
        let mut mech = self.mech.lp(y, coef(9000.)) * self.gains[2];
        if s.calibration {
            return mech;
        }
        mech *= p.mech_level;
        if !p.pump {
            return mech;
        }
        s.cam -= s.cam * DT / 0.007;
        s.seat -= s.seat * DT / 0.0016;
        let rattle = self.head.run(s.cam_noise.bipolar() * s.cam);
        let tap = self.needle.run(s.cam_noise.bipolar() * s.seat);
        mech *= 1. - s.running * (0.48 + 0.33 * self.turbo);
        mech + (0.30 + 1.65 * (s.rpm / p.redline) + 0.45 * self.turbo) * (2.5 * rattle + 1.16 * tap)
    }
    fn calibrate(p: &'static Preset) -> [f64; 3] {
        let mut m = Self::new(p, 0);
        m.s.cold = 0.;
        m.hold(p.redline * 0.7, 1., false);
        m.heat = 1.;
        m.turbo = 1.;
        m.s.calibration = true;
        let mut hp = [Pole::default(); 3];
        let mut sums = [0.; 3];
        let mut count = 0.;
        for i in 0..81600 {
            let [l, r, x, y] = m.step();
            let a = hp[0].hp(l, coef(35.));
            let b = hp[1].hp(r, coef(35.));
            let c = hp[2].hp(x, coef(35.));
            if i > 43200 {
                sums[0] += a * a + b * b;
                sums[1] += c * c;
                sums[2] += y * y;
                count += 1.;
            }
        }
        sums.map(|v| 1. / (v / count + 1e-12).sqrt())
    }
}

/// Externally driven engine with exterior stereo microphones.
pub struct Engine {
    motor: Motor,
    studio: Studio,
    seed: u32,
}
impl Engine {
    /// Original TDI constructor.
    pub fn new(seed: u32) -> Self {
        Self::with_preset(Preset::by_name("1.9 TDI").unwrap(), seed)
    }
    /// Construct off the audio thread. Calibration is cached per preset.
    pub fn with_preset(p: &'static Preset, seed: u32) -> Self {
        use std::sync::OnceLock;
        static GAINS: OnceLock<Vec<OnceLock<[f64; 3]>>> = OnceLock::new();
        let gains = GAINS.get_or_init(|| PRESETS.iter().map(|_| OnceLock::new()).collect());
        let i = PRESETS.iter().position(|v| std::ptr::eq(p, v)).unwrap();
        let mut motor = Motor::new(p, seed);
        motor.gains = *gains[i].get_or_init(|| Motor::calibrate(p));
        Self {
            motor,
            studio: Studio::new(),
            seed,
        }
    }
    pub fn preset(&self) -> &'static Preset {
        self.motor.s.p
    }
    /// Rebuild off the audio thread with the original seed and preset.
    pub fn reset(&mut self) {
        *self = Self::with_preset(self.preset(), self.seed);
    }
    /// Set externally driven speed and pedal until the next call.
    pub fn hold(&mut self, rpm: f64, gas: f64, cut: bool) {
        let limit = (self.preset().redline * 1.25).max(6000.);
        self.motor.hold(
            if rpm.is_finite() {
                rpm.clamp(0., limit)
            } else {
                0.
            },
            if gas.is_finite() {
                gas.clamp(0., 1.)
            } else {
                0.
            },
            cut,
        );
    }
    pub fn render(&mut self, out: &mut [[f32; 2]]) {
        for frame in out {
            *frame = self.studio.frame(&mut self.motor);
        }
    }
}
