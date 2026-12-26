use super::*;
#[derive(Default)]
pub struct Effects {
    pub ringing: f64,
    pub ring1: Pole,
    pub ring2: Pole,
    last: f64,
    phase: f64,
    wobble: f64,
    release: f64,
    amp: f64,
    chop: f64,
    whistle: Pole,
    bov_low: Pole,
    bov_high: Pole,
    prop_phase: f64,
    prop_low: Pole,
    prop_high: Pole,
    tank: f64,
    leak: f64,
    push: f64,
    sway: Pole,
    x: f64,
    v: f64,
    gut: f64,
    grip: f64,
    wet: Pole,
    soft: Pole,
    previous: f64,
    cheeks: Option<Band>,
}
impl Effects {
    pub fn new() -> Self {
        Self {
            tank: 1.,
            x: -1.,
            grip: 1.,
            cheeks: Some(Band::new(250., 1.1)),
            ..Default::default()
        }
    }
    pub fn valve(&mut self, s: &State, filtered: f64, turbo: &mut f64) {
        let p = s.p;
        if self.last - filtered > 0.35
            && s.boost > 0.22e5
            && self.release <= 0.
            && p.bov != Valve::None
        {
            self.release = if p.bov == Valve::BlowOff { 0.55 } else { 0.95 };
            self.amp = (s.boost / (p.boost_bar * 1e5)).clamp(0., 1.);
            self.chop = 0.;
            if p.bov == Valve::BlowOff {
                *turbo *= 0.8;
            }
        }
        self.last += (filtered - self.last) * DT * 9.;
    }
    pub fn blower(&mut self, s: &mut State, turbo: f64) -> f64 {
        let p = s.p;
        if p.blown == Blown::None {
            return 0.;
        }
        self.wobble += 0.0006 * (s.rng.bipolar() - self.wobble);
        if p.blown == Blown::Roots {
            self.phase = (self.phase
                + s.omega / (2. * PI) * 2.15 * 6. * (1. + 0.004 * self.wobble) * DT)
                .fract();
            let a = 2. * PI * self.phase;
            let lvl = (0.10 + 0.9 * s.boost / (p.boost_bar * 1e5))
                * (s.rpm / p.redline * 1.5).clamp(0., 1.);
            return (a.sin()
                + 0.55 * (2. * a + 0.7).sin()
                + 0.32 * (3. * a + 1.9).sin()
                + 0.15 * (4. * a).sin())
                * lvl
                * 0.13
                * p.whistle;
        }
        let rps = (250. + 2150. * turbo) / p.spool.sqrt();
        self.phase = (self.phase + rps * (1. + 0.05 * self.wobble) * DT).fract();
        let level = turbo.powf(1.6) * (0.35 + 0.65 * s.throttle);
        let mut y = ((2. * PI * self.phase).sin() * 0.55 + 0.30 * (4. * PI * self.phase).sin())
            * level
            * 0.075
            * p.whistle;
        y += self.whistle.lp(s.rng.bipolar(), coef(9000.))
            * level
            * turbo
            * 0.045
            * p.whistle
            * p.turbo_hiss;
        if self.release > 0. {
            self.release -= DT;
            let noise = self
                .bov_high
                .hp(self.bov_low.lp(s.rng.bipolar(), coef(5200.)), coef(900.));
            if p.bov == Valve::BlowOff {
                let t = 0.55 - self.release;
                y += noise * self.amp * (-t * 8.5).exp() * (1. - (-t * 220.).exp()) * 0.95;
            } else {
                let t = 0.95 - self.release;
                self.chop = (self.chop + (27. - 15. * t) * DT).fract();
                let chop = (-self.chop * 5.5).exp() * (1. - (-self.chop * 60.).exp());
                y += noise * self.amp * chop * (-t * 2.6).exp() * 1.5;
                y += (2. * PI * self.phase * 0.5).sin() * chop * self.amp * (-t * 3.).exp() * 0.10;
            }
        }
        y
    }
    pub fn prop(&mut self, s: &mut State) -> f64 {
        let p = s.p;
        let n = s.rpm / p.redline;
        self.prop_phase += s.omega / (2. * PI) * p.prop_gear * p.prop_blades * DT;
        if self.prop_phase >= 1. {
            self.prop_phase = self.prop_phase.fract();
            self.wobble = 0.18 * s.rng.bipolar();
        }
        let w = 0.11 - 0.05 * n.clamp(0., 1.);
        let x = (self.prop_phase - 0.5) / w;
        let bump = -x * (-0.5 * x * x).exp();
        let swish = self
            .prop_high
            .hp(self.prop_low.lp(s.rng.bipolar(), coef(700.)), coef(60.))
            * (0.35 + 1.4 * (-0.5 * x * x).exp());
        (bump * (1. + self.wobble) + swish * 1.6) * n.clamp(0., 1.1).powf(2.1) * p.prop_level * 1.3
    }
    pub fn flap(&mut self, s: &mut State) -> f64 {
        let n = (s.rpm / s.p.redline).clamp(0., 1.);
        self.tank += DT
            * if s.throttle > 0.05 {
                (0.25 - self.tank) / 3.
            } else {
                (1. - self.tank) / 1.2
            };
        if self.leak > 0. {
            self.leak -= DT;
        } else if s.throttle < 0.05 && s.rng.unit() < DT * 0.35 {
            self.leak = 0.05 + 0.15 * s.rng.unit();
        }
        let to = s.throttle.sqrt() * (1.3 + 1.7 * self.tank) * if s.cut { 0.3 } else { 1. }
            + if self.leak > 0. { 1.25 } else { 0. };
        self.push += (to - self.push) * DT / if to > self.push { 0.02 } else { 0.25 };
        let tune = (50. + 45. * n)
            * (0.45 + 0.35 * self.push.min(3.))
            * (30. * self.sway.lp(s.rng.bipolar(), coef(2.5))).exp();
        let w = 2. * PI * tune;
        let flow = 0.1 * (25. * self.x.max(0.)).tanh() * self.gut.sqrt();
        self.gut = (self.gut + DT * (90. * (self.push - self.gut) - 3500. * flow)).max(0.);
        let shut = self.x < 0.;
        self.v += DT
            * (w * w * (self.gut - self.grip - self.x * if shut { 4. } else { 1. })
                - w * if shut { 1.6 } else { 0.25 } * self.v);
        self.x += DT * self.v;
        if !shut && self.x < 0. {
            self.grip = 1.
                + 0.22
                    * s.rng.unit()
                    * if s.rng.unit() < 0.12 * (1.6 - self.tank) {
                        2.
                    } else {
                        1.
                    };
        }
        let jet = flow * (1. + 0.10 * self.wet.lp(s.rng.bipolar(), coef(3500.)));
        let y = self
            .soft
            .lp((jet - self.previous) * SR / 2000., coef(2600.));
        self.previous = jet;
        y + 0.7 * self.cheeks.as_mut().unwrap().run(y)
    }
}
