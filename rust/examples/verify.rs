//! Run with the path to the compiled upstream oracle, optionally followed by
//! an exact preset name. The oracle is only needed for this comparison.
use firing_order::{Engine, PRESETS, Preset};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

fn trace(p: &Preset) -> Vec<(f64, f64, bool)> {
    let mut blocks = Vec::new();
    let mid = p.idle + (p.redline - p.idle) * 0.45;
    let high = p.redline * 0.94;
    for (from, to, gas, cut, n) in [
        (p.idle, p.idle, 0., false, 50),
        (p.idle, mid, 0.4, false, 45),
        (mid, mid, 0.25, false, 25),
        (mid, mid, 1., false, 30),
        (mid, high, 1., false, 95),
        (high, p.redline * 1.01, 1., false, 25),
        (p.redline * 1.01, mid, 0., true, 12),
        (mid, high, 0.9, false, 60),
        (high, p.idle, 0., false, 110),
        (p.idle, p.idle, 0., false, 48),
    ] {
        for i in 0..n {
            blocks.push((from + (to - from) * i as f64 / n as f64, gas, cut));
        }
    }
    blocks
}
fn compare(oracle: &str, dir: &Path, i: usize, p: &'static Preset) -> bool {
    let path = dir.join(format!("upstream-{}.wav", i + 1));
    let mut child = Command::new(oracle)
        .arg(p.name)
        .arg(&path)
        .stdin(Stdio::piped())
        .spawn()
        .expect("start C++ reference");
    let mut input = child.stdin.take().unwrap();
    let controls = trace(p);
    for &(rpm, gas, cut) in &controls {
        writeln!(input, "{rpm} {gas} {}", cut as u8).unwrap();
    }
    drop(input);
    let mut engine = Engine::with_preset(p, 0);
    let mut block = [[0.; 2]; 480];
    let mut pcm = Vec::with_capacity(controls.len() * 1920);
    for (rpm, gas, cut) in controls {
        engine.hold(rpm, gas, cut);
        engine.render(&mut block);
        for v in block.into_iter().flatten() {
            assert!(v.is_finite() && v.abs() <= 0.981, "{} produced {v}", p.name);
            pcm.extend_from_slice(&((v as f64 * 32767.).round() as i16).to_le_bytes());
        }
    }
    assert!(child.wait().unwrap().success());
    let wav = std::fs::read(path).unwrap();
    let reference = &wav[44..];
    assert_eq!(reference.len(), pcm.len());
    assert!(reference.iter().any(|&v| v != 0));
    let mut rust = wav[..44].to_vec();
    rust.extend_from_slice(&pcm);
    std::fs::write(dir.join(format!("rust-{}.wav", i + 1)), rust).unwrap();
    let mut first = None;
    let mut max = 0;
    let mut count = 0;
    for (j, (a, b)) in pcm
        .as_chunks::<2>()
        .0
        .iter()
        .zip(reference.as_chunks::<2>().0)
        .enumerate()
    {
        if a != b {
            first.get_or_insert(j / 2);
            count += 1;
            max = max.max(i16::from_le_bytes(*a).abs_diff(i16::from_le_bytes(*b)));
        }
    }
    println!(
        "{:2} {:22} {count} differences, max {max}, first frame {first:?}",
        i + 1,
        p.name
    );
    count == 0
}
fn main() {
    let mut args = std::env::args().skip(1);
    let oracle = args.next().expect("pass the C++ reference executable path");
    let filter = args.next();
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/comparison");
    std::fs::create_dir_all(&dir).unwrap();
    let mut total = 0;
    let mut exact = 0;
    for (i, p) in PRESETS.iter().enumerate() {
        if filter.as_ref().is_some_and(|s| s != p.name) {
            continue;
        }
        total += 1;
        if compare(&oracle, &dir, i, p) {
            exact += 1;
        }
    }
    assert!(total > 0, "unknown preset");
    println!("{exact}/{total} exact PCM16 matches");
    if total != exact {
        std::process::exit(1);
    }
}
#[test]
fn upstream_levels_for_every_preset() {
    // One second per RMS window, measured on the upstream PCM16 output.
    let levels = [
        (
            "Muscle V8",
            [0.0897102, 0.1387835, 0.1862628, 0.1364857, 0.0380383],
        ),
        (
            "Supercharged V8",
            [0.0880945, 0.1464313, 0.1596065, 0.1095287, 0.0320352],
        ),
        (
            "Flat-plane V8",
            [0.1165201, 0.1642745, 0.2749603, 0.1639679, 0.0583711],
        ),
        (
            "Exotic V10",
            [0.0780912, 0.1439980, 0.1661957, 0.1478395, 0.0368522],
        ),
        (
            "Grand Tourer V12",
            [0.0810217, 0.1479509, 0.1503876, 0.1251628, 0.0290277],
        ),
        (
            "Grand Prix V10",
            [0.0829464, 0.1386769, 0.1581355, 0.1391862, 0.0463157],
        ),
        (
            "Air-cooled Flat-six",
            [0.0801922, 0.1277206, 0.1521551, 0.1135758, 0.0340898],
        ),
        (
            "Turbo Straight-six",
            [0.0958778, 0.1552924, 0.1637327, 0.1247720, 0.0550804],
        ),
        (
            "Rally Five-cylinder",
            [0.0998864, 0.1468975, 0.1802497, 0.1273301, 0.0570682],
        ),
        (
            "Hot Hatch Four",
            [0.0964564, 0.1312178, 0.1720321, 0.1168362, 0.0576913],
        ),
        (
            "Boxer Four Turbo",
            [0.0600492, 0.1091070, 0.1423019, 0.1068352, 0.0259940],
        ),
        (
            "Twin-rotor Rotary",
            [0.1127922, 0.1560880, 0.1690960, 0.1244011, 0.0637576],
        ),
        (
            "Cruiser V-twin",
            [0.0674400, 0.1386156, 0.1693247, 0.1299074, 0.0279596],
        ),
        (
            "Superbike Four",
            [0.0787798, 0.1448748, 0.1725164, 0.1414440, 0.0396122],
        ),
        (
            "Two-stroke Dirt Bike",
            [0.0948676, 0.1224938, 0.1340354, 0.1057485, 0.0484224],
        ),
        (
            "Semi-truck Diesel",
            [0.0737611, 0.1141840, 0.1436733, 0.1411993, 0.0728743],
        ),
        (
            "Radial Aircraft",
            [0.1467435, 0.1405627, 0.1949383, 0.1435789, 0.0652432],
        ),
        (
            "Fighter-plane V12",
            [0.0965463, 0.1426693, 0.1718446, 0.1336720, 0.0294197],
        ),
        (
            "Fart Engine",
            [0.0781537, 0.1159289, 0.1098864, 0.0881441, 0.0009256],
        ),
        (
            "1.9 TDI",
            [0.1429566, 0.1454844, 0.1467726, 0.1518046, 0.1594961],
        ),
        (
            "Street Triple",
            [0.0748527, 0.1409075, 0.1937360, 0.1551298, 0.0279531],
        ),
        (
            "2.0 TSI EA888",
            [0.1309641, 0.1480588, 0.2182219, 0.1458908, 0.0609524],
        ),
        (
            "VW Type 1 Flat-four",
            [0.1439617, 0.1495189, 0.1713671, 0.1466972, 0.1074796],
        ),
        (
            "4-Rotor Wankel",
            [0.0932914, 0.1275260, 0.1496045, 0.1196420, 0.0689448],
        ),
        (
            "Cosworth GMA V12",
            [0.0934890, 0.1611315, 0.1881144, 0.1624635, 0.0284014],
        ),
        (
            "VQ35 Trumpet V6",
            [0.0779356, 0.1423095, 0.1795299, 0.1329854, 0.0314124],
        ),
        (
            "2 AM Fart Can Civic",
            [0.0801590, 0.1268043, 0.1586761, 0.1294395, 0.0336319],
        ),
    ];
    assert_eq!(levels.len(), PRESETS.len());
    for (p, (name, expected)) in PRESETS.iter().zip(levels) {
        assert_eq!(p.name, name);
        let mut engine = Engine::with_preset(p, 0);
        let mut power = [0.; 5];
        let mut block = [[0.; 2]; 480];
        for (i, (rpm, gas, cut)) in trace(p).into_iter().enumerate() {
            engine.hold(rpm, gas, cut);
            engine.render(&mut block);
            for v in block.into_iter().flatten() {
                assert!(v.is_finite() && v.abs() <= 0.981, "{name} produced {v}");
                power[i / 100] += (v as f64).powi(2);
            }
        }
        for (i, (sum, target)) in power.into_iter().zip(expected).enumerate() {
            let rms = (sum / 96000.).sqrt();
            assert!(
                (rms - target).abs() < 0.001,
                "{name} second {i}: expected {target}, got {rms}"
            );
        }
    }
}
#[test]
fn mixer_preserves_each_preset_across_reset() {
    use firing_order::MixerEngine;
    for p in PRESETS {
        let mut engine = MixerEngine::with_preset(p, 42);
        let mut a = [[0.; 2]; 4410];
        let mut b = a;
        engine.hold(p.redline * 0.75, 1., false);
        engine.render(&mut a);
        engine.reset();
        engine.hold(p.redline * 0.75, 1., false);
        for block in b.chunks_mut(127) {
            engine.render(block);
        }
        assert!(
            a == b,
            "{} changed after reset or at a block boundary",
            p.name
        );
        assert!(a.iter().flatten().all(|v| v.is_finite()));
        assert!(
            a.iter().flatten().any(|v| v.abs() > 1e-5),
            "{} silent",
            p.name
        );
    }
}
