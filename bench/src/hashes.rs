//! Blurhashes of 32-pixel thumbnails.

use std::time::{Duration, Instant};

use crate::tools::{Checksum, Random, report};

const HASHES: usize = 2_000;

/// Smooth colour with some noise.
fn thumbnail(random: &mut Random, width: u32, height: u32) -> Vec<u8> {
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

pub fn run() {
    let mut random = Random::new(1);
    let mut encoding = Duration::ZERO;
    let mut decoding = Duration::ZERO;
    let mut hashes = Checksum::new();
    let mut pixels = Checksum::new();
    for _ in 0..HASHES {
        let width = 1 + random.below(32) as u32;
        let height = 1 + random.below(32) as u32;
        let image = thumbnail(&mut random, width, height);

        let start = Instant::now();
        let hash = rattle_blurhash::encode(4, 3, width, height, image.as_slice()).expect("encodes");
        encoding += start.elapsed();
        hashes.add_bytes(hash.as_bytes());

        let start = Instant::now();
        let back = rattle_blurhash::decode(hash.as_str(), 32, 32, 1.0).expect("decodes");
        decoding += start.elapsed();
        pixels.add_bytes(back.as_slice());
    }
    report("blurhash_encode", HASHES, encoding, hashes);
    report("blurhash_decode_32x32", HASHES, decoding, pixels);

    // Every cosine that a 4x3 hash of such a thumbnail can ask for, bit for bit.
    let start = Instant::now();
    let mut bits = Checksum::new();
    let mut count = 0;
    for component in 0..4u32 {
        for size in 1..=32u32 {
            let step = std::f32::consts::PI * component as f32 / size as f32;
            for x in 0..size {
                bits.add(u64::from(rattle_blurhash::util::cos(step * x as f32).to_bits()));
                count += 1;
            }
        }
    }
    report("blurhash_cosines", count, start.elapsed(), bits);
}
