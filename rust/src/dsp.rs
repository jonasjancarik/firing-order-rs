use super::{PI, SR};

pub struct Noise(pub u32);
impl Noise {
    pub fn unit(&mut self) -> f64 {
        let mut s = self.0;
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        self.0 = s;
        s as f64 / 4294967296.
    }
    pub fn bipolar(&mut self) -> f64 {
        2. * self.unit() - 1.
    }
    pub fn gaussian(&mut self) -> f64 {
        (self.unit() + self.unit() + self.unit() + self.unit() - 2.) * 1.732
    }
}
pub fn coef(hz: f64) -> f64 {
    1. - (-2. * PI * hz / SR).exp()
}
#[derive(Default, Copy, Clone)]
pub struct Pole(f64);
impl Pole {
    pub fn lp(&mut self, x: f64, a: f64) -> f64 {
        self.0 += a * (x - self.0);
        self.0
    }
    pub fn hp(&mut self, x: f64, a: f64) -> f64 {
        x - self.lp(x, a)
    }
}
pub struct Band {
    b: f64,
    a1: f64,
    a2: f64,
    z1: f64,
    z2: f64,
}
impl Band {
    pub fn new(f: f64, q: f64) -> Self {
        let w = 2. * PI * f / SR;
        let a = w.sin() / (2. * q);
        Self {
            b: a / (1. + a),
            a1: -2. * w.cos() / (1. + a),
            a2: (1. - a) / (1. + a),
            z1: 0.,
            z2: 0.,
        }
    }
    pub fn run(&mut self, x: f64) -> f64 {
        let y = self.b * x + self.z1;
        self.z1 = -self.a1 * y + self.z2;
        self.z2 = -self.b * x - self.a2 * y;
        y
    }
}

pub struct Delay {
    buf: Vec<f32>,
    pos: usize,
    mask: usize,
}
impl Delay {
    pub fn new(samples: f64) -> Self {
        let n = (samples as usize + 8).next_power_of_two();
        Self {
            buf: vec![0.; n],
            pos: 0,
            mask: n - 1,
        }
    }
    pub fn push(&mut self, x: f64) {
        self.buf[self.pos] = x as f32;
        self.pos = (self.pos + 1) & self.mask;
    }
    pub fn read(&self, d: f64) -> f64 {
        let i = d as usize;
        let f = d - i as f64;
        let p = self.pos.wrapping_sub(i);
        self.buf[p & self.mask] as f64 * (1. - f)
            + self.buf[p.wrapping_sub(1) & self.mask] as f64 * f
    }
}

// Two travelling pressure waves, with fractional transit time and wall losses.
pub struct Pipe {
    forward: Delay,
    backward: Delay,
    loss: [Pole; 2],
    attenuation: f64,
    delay: f64,
    gain: f64,
    steep: f64,
    shift: f64,
    pub z: f64,
    pub y: f64,
    pub f: f64,
    pub b: f64,
}
impl Pipe {
    pub fn new(
        length: f64,
        area: f64,
        speed: f64,
        density: f64,
        hz: f64,
        gain: f64,
        steep: f64,
    ) -> Self {
        let z = density * speed / area;
        let delay = (length / speed * SR).max(3.);
        let line = || Delay::new(delay * 1.5 + 8.);
        Self {
            forward: line(),
            backward: line(),
            loss: [Pole::default(); 2],
            attenuation: coef(hz),
            delay,
            gain,
            steep,
            shift: 0.,
            z,
            y: 1. / z,
            f: 0.,
            b: 0.,
        }
    }
    pub fn arrive(&mut self, speed: f64) {
        let d = self.delay / speed;
        self.shift += 0.25 * ((self.f * 8.9e-6 * self.steep).clamp(-0.14, 0.14) - self.shift);
        self.f = self.loss[0].lp(
            self.forward.read((d * (1. - self.shift)).max(1.)),
            self.attenuation,
        ) * self.gain;
        self.b = self.loss[1].lp(self.backward.read(d.max(1.)), self.attenuation) * self.gain;
    }
    pub fn send(&mut self, f: f64, b: f64) {
        self.forward.push(f);
        self.backward.push(b);
    }
}
