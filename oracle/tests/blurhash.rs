//! rattle_blurhash against blurhash 0.2.3.

use std::sync::atomic::{AtomicU32, Ordering};

use oracle_blurhash::Random;

fn same(a: Result<String, rattle_blurhash::Error>, b: Result<String, blurhash::Error>, what: &str) {
    match (a, b) {
        (Ok(a), Ok(b)) => assert_eq!(a, b, "{what}"),
        (Err(a), Err(b)) => assert_eq!(format!("{a:?} {a}"), format!("{b:?} {b}"), "{what}"),
        (a, b) => panic!("{what}: {a:?} against {b:?}"),
    }
}

fn same_pixels(
    a: Result<Vec<u8>, rattle_blurhash::Error>,
    b: Result<Vec<u8>, blurhash::Error>,
    what: &str,
) -> bool {
    match (a, b) {
        (Ok(a), Ok(b)) => {
            assert!(a == b, "{what}: pixels differ");
            true
        }
        (Err(a), Err(b)) => {
            assert_eq!(format!("{a:?} {a}"), format!("{b:?} {b}"), "{what}");
            false
        }
        (a, b) => panic!("{what}: {:?} against {:?}", a.map(|p| p.len()), b.map(|p| p.len())),
    }
}

fn picture(random: &mut Random, width: u32, height: u32) -> Vec<u8> {
    let kind = random.below(4);
    let flat = random.next().to_le_bytes();
    let mut out = Vec::new();
    for y in 0..height {
        for x in 0..width {
            for channel in 0..4u32 {
                out.push(match kind {
                    0 => random.next() as u8,
                    1 => (x * 255 / width) as u8 ^ (channel * 85) as u8,
                    2 => ((x * (channel + 1) + y * 7) % 256) as u8,
                    _ => flat[channel as usize],
                });
            }
        }
    }
    out
}

#[test]
fn encode_and_decode() {
    let seed = 11;
    let mut random = Random::new(seed);
    let cases = 20_000;
    for case in 0..cases {
        let (width, height) = (random.range(1, 48) as u32, random.range(1, 48) as u32);
        let image = picture(&mut random, width, height);
        let (x, y) = if case % 2 == 0 {
            (4, 3)
        } else {
            (random.below(11) as u32, random.below(11) as u32)
        };
        let what = format!("case {case}: {x}x{y} components of {width}x{height}");
        let hash = rattle_blurhash::encode(x, y, width, height, &image);
        same(hash, blurhash::encode(x, y, width, height, &image), &what);
        if let Ok(hash) = rattle_blurhash::encode(x, y, width, height, &image) {
            let (w, h) = (random.range(1, 40) as u32, random.range(1, 40) as u32);
            let punch = [1.0, 0.5, 2.0, 0.0][random.below(4) as usize];
            assert!(same_pixels(
                rattle_blurhash::decode(&hash, w, h, punch),
                blurhash::decode(&hash, w, h, punch),
                &what
            ));
        }
    }
    println!("encode and decode: seed {seed}, {cases} pictures");
}

#[test]
fn arbitrary_hashes() {
    const ALPHABET: &[u8] =
        b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz#$%*+,-.:;=?@[]^_{|}~";
    let seed = 12;
    let mut random = Random::new(seed);
    let (cases, mut accepted) = (100_000, 0);
    for case in 0..cases {
        let (x, y) = (random.range(1, 9), random.range(1, 9));
        let mut text = vec![ALPHABET[(x - 1 + (y - 1) * 9) as usize]];
        for _ in 0..3 + 2 * x * y {
            text.push(ALPHABET[random.below(83) as usize]);
        }
        if random.chance(4) {
            let at = random.below(text.len() as u64) as usize;
            text[at] = random.below(128) as u8;
        }
        if random.chance(8) {
            text.truncate(random.below(text.len() as u64 + 1) as usize);
        }
        let mut text = String::from_utf8(text).unwrap();
        if random.chance(20) {
            text.push('é');
        }
        accepted += usize::from(same_pixels(
            rattle_blurhash::decode(&text, 5, 4, 1.0),
            blurhash::decode(&text, 5, 4, 1.0),
            &format!("case {case}: {text:?}"),
        ));
    }
    println!("arbitrary hashes: seed {seed}, {cases} compared, {accepted} accepted");
}

/// The four places where rattle_blurhash does not call what the original calls. Billions of inputs:
/// run with `--release -- --ignored`.
#[test]
#[ignore = "minutes without --release"]
fn every_float_through_the_replaced_functions() {
    use rattle_blurhash::util::{cos, linear_to_srgb, sign_sqrt, sign_square};
    let threads = 4u32;
    let different = AtomicU32::new(0);
    let different = &different;
    // blurhash 0.2.3 without its `fast-linear-to-srgb` feature.
    let original = |value: f32| {
        let v = value.clamp(0., 1.);
        if v <= 0.003_130_8 {
            (v * 12.92 * 255. + 0.5).round() as u8
        } else {
            ((1.055 * 255.) * f32::powf(v, 1. / 2.4) - (0.055 * 255. - 0.5)).round() as u8
        }
    };
    let quantise = |root: f32| (root * 9. + 9.5).floor() as i32;
    std::thread::scope(|scope| {
        for thread in 0..threads {
            scope.spawn(move || {
                // Not negative, infinities and NaN included; a negative one only flips the sign.
                for bits in (thread..=0x7fff_ffff).step_by(threads as usize) {
                    let v = f32::from_bits(bits);
                    let (a, b) = (sign_sqrt(v), f32::powf(v, 0.5));
                    assert_eq!(quantise(a), quantise(b), "root of {v:e}");
                    assert_eq!(quantise(-a), quantise(-b), "root of -{v:e}");
                    if v < 120.0 && cos(v).to_bits() != v.cos().to_bits() {
                        println!("cosine of {v:e} ({bits:x}) differs");
                        different.fetch_add(1, Ordering::Relaxed);
                    }
                    assert_eq!(linear_to_srgb(v), original(v), "sRGB of {v:e}");
                    assert_eq!(linear_to_srgb(-v), original(-v), "sRGB of -{v:e}");
                }
            });
        }
    });
    assert_eq!(different.load(Ordering::Relaxed), 0, "cosines differ");
    for q in 0..19 {
        let v = (q as f32 - 9.) / 9.;
        assert_eq!(sign_square(v), f32::copysign(f32::powf(v.abs(), 2.0), v));
    }
    println!("compared 2^32 sRGB values and roots, {} cosines and 19 squares", 120.0f32.to_bits());
}
