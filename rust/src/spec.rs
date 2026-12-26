#[derive(PartialEq, Eq, Clone, Copy)]
pub(crate) enum Kind {
    FourStroke,
    TwoStroke,
    Rotary,
}
#[derive(PartialEq, Eq, Clone, Copy)]
pub(crate) enum Blown {
    None,
    Turbo,
    Roots,
}
#[derive(PartialEq, Eq, Clone, Copy)]
pub(crate) enum Valve {
    None,
    BlowOff,
    Flutter,
}
/// Immutable upstream sound settings. Select by name from PRESETS.
pub struct Preset {
    pub name: &'static str,
    pub(crate) kind: Kind,
    pub(crate) blown: Blown,
    pub(crate) bov: Valve,
    pub(crate) diesel: bool,
    pub(crate) pump: bool,
    pub(crate) plain: bool,
    pub(crate) flap: bool,
    pub(crate) propeller: bool,
    pub(crate) cross_after: i32,
    pub(crate) litres: f64,
    pub(crate) bore_stroke: f64,
    pub(crate) compression: f64,
    pub(crate) rod_ratio: f64,
    pub idle: f64,
    pub redline: f64,
    pub(crate) breath: f64,
    pub(crate) evo: f64,
    pub(crate) evc: f64,
    pub(crate) ivo: f64,
    pub(crate) ivc: f64,
    pub(crate) burn_var: f64,
    pub(crate) burn_dur: f64,
    pub(crate) header_dia: f64,
    pub(crate) cross_mix: f64,
    pub(crate) steep: f64,
    pub(crate) ex_noise: f64,
    pub(crate) intake_hiss: f64,
    pub(crate) turbo_hiss: f64,
    pub(crate) air_hz: f64,
    pub(crate) runner_len: f64,
    pub(crate) plenum: f64,
    pub(crate) duct_len: f64,
    pub(crate) boost_bar: f64,
    pub(crate) spool: f64,
    pub(crate) whistle: f64,
    pub(crate) bare: f64,
    pub(crate) crackle: f64,
    pub(crate) catalyst: f64,
    pub(crate) ex_level: f64,
    pub(crate) in_level: f64,
    pub(crate) mech_level: f64,
    pub(crate) shift_time: f64,
    pub(crate) prop_gear: f64,
    pub(crate) prop_blades: f64,
    pub(crate) prop_level: f64,
    pub(crate) block: [f64; 3],
    /// Firing angle, bank, header length and shared header index.
    pub(crate) cylinders: &'static [(f64, usize, f64, usize)],
    /// Length, diameter, loss cutoff and gain.
    pub(crate) pipes: &'static [(f64, f64, f64, f64)],
}
impl Preset {
    pub fn by_name(name: &str) -> Option<&'static Self> {
        PRESETS.iter().find(|p| p.name == name)
    }
    pub(crate) fn cycle(&self) -> f64 {
        match self.kind {
            Kind::FourStroke => 720.,
            Kind::TwoStroke => 360.,
            Kind::Rotary => 1080.,
        }
    }
    pub(crate) fn plain_sound(&self) -> bool {
        self.plain || self.flap
    }
}
include!("presets.rs");
