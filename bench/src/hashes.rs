//! Blurhashes of pictures of several sizes.

use std::time::Instant;

use crate::tools::{Checksum, Random, report};

/// Smooth colour with some noise.
pub fn picture(random: &mut Random, width: u32, height: u32) -> Vec<u8> {
    let (dx, dy, dz) = (random.below(9), random.below(9), random.below(9));
    let mut out = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..u64::from(height) {
        for x in 0..u64::from(width) {
            out.push((x * dx + y + random.below(4)) as u8);
            out.push((y * dy + random.below(4)) as u8);
            out.push(((x + y) * dz + random.below(4)) as u8);
            out.push(255u8);
        }
    }
    out
}

/// Components across and down, the side of the picture, and how often.
pub const SIZES: [(u32, u32, u32, usize); 4] = [(4, 3, 32, 2000), (4, 3, 256, 100), (9, 9, 32, 500), (4, 3, 1024, 6)];

pub fn run() {
    let mut random = Random::new(1);
    for (across, down, side, times) in SIZES {
        let image = picture(&mut random, side, side);

        let mut sum = Checksum::new();
        let start = Instant::now();
        for _ in 0..times {
            let hash = rattle_blurhash::encode(across, down, side, side, image.as_slice()).expect("encodes");
            sum.add_bytes(hash.as_bytes());
        }
        report(&format!("encode_{across}x{down}_{side}"), times, start.elapsed(), sum);

        let hash = rattle_blurhash::encode(across, down, side, side, image.as_slice()).expect("encodes");
        let mut sum = Checksum::new();
        let start = Instant::now();
        for _ in 0..times {
            let pixels = rattle_blurhash::decode(hash.as_str(), side, side, 1.0).expect("decodes");
            sum.add(u64::from(pixels[pixels.len() / 2]));
        }
        report(&format!("decode_{across}x{down}_{side}"), times, start.elapsed(), sum);
    }
}
