use firing_order::{Engine, RATE};
use std::io::{self, Write};
fn main() -> io::Result<()> {
    let mut engine = Engine::new(0);
    let mut samples = Vec::new();
    let mut block = [[0.; 2]; 480];
    let start = std::time::Instant::now();
    drive(|rpm, gas, cut| {
        println!("{rpm} {gas} {}", cut as u8);
        engine.hold(rpm, gas, cut);
        engine.render(&mut block);
        for v in block.into_iter().flatten() {
            samples.extend_from_slice(&((v as f64 * 32767.).round() as i16).to_le_bytes());
        }
    });
    eprintln!(
        "Rendered {:.1}s in {:?}",
        samples.len() as f64 / 4. / RATE as f64,
        start.elapsed()
    );
    let mut file = std::fs::File::create("tdi.wav")?;
    let len = samples.len() as u32;
    file.write_all(b"RIFF")?;
    file.write_all(&(len + 36).to_le_bytes())?;
    file.write_all(b"WAVEfmt ")?;
    for x in [16, 0x20001, RATE, RATE * 4, 0x100004] {
        file.write_all(&x.to_le_bytes())?;
    }
    file.write_all(b"data")?;
    file.write_all(&len.to_le_bytes())?;
    file.write_all(&samples)
}
fn drive(mut visit: impl FnMut(f64, f64, bool)) {
    // 10 ms control intervals, with a short fuel cut during the shift.
    for (from, to, gas, cut, count) in [
        (900., 900., 0., false, 150),
        (900., 1900., 0.4, false, 100),
        (1900., 1900., 0.3, false, 70),
        (1900., 1900., 1., false, 70),
        (1900., 4200., 1., false, 200),
        (4200., 2600., 0., true, 20),
        (2600., 3700., 0.8, false, 150),
        (3700., 900., 0., false, 240),
        (900., 900., 0., false, 100),
    ] {
        for i in 0..count {
            let rpm = from + (to - from) * i as f64 / count as f64;
            visit(rpm, gas, cut);
        }
    }
}
#[test]
fn matches_upstream_drive_levels() {
    // Per-second stereo RMS from the 16-bit C++ reference, before resampling.
    let expected = [
        0.1499967, 0.1362307, 0.1422697, 0.2466925, 0.2019691, 0.1343392, 0.1593657, 0.1373078,
        0.2071122, 0.1872910, 0.1304412,
    ];
    let mut engine = Engine::new(0);
    let mut block = [[0.; 2]; 480];
    let mut power = [0.; 11];
    let mut n = 0;
    drive(|rpm, gas, cut| {
        engine.hold(rpm, gas, cut);
        engine.render(&mut block);
        for v in block.into_iter().flatten() {
            assert!(v.is_finite() && v.abs() <= 0.98);
            power[n / 100] += (v as f64).powi(2);
        }
        n += 1;
    });
    assert_eq!(n, 1100);
    for (i, p) in power.iter().enumerate() {
        let rms = (p / 96000.).sqrt();
        assert!((rms - expected[i]).abs() < 0.001, "second {i}: {rms}");
    }
}
