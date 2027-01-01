//! Each line: a workload, a library, and the median and every run's nanoseconds for one call.

use std::hint::black_box;
use std::time::Instant;

#[path = "../../src/hashes.rs"]
#[allow(dead_code)]
mod hashes;
#[path = "../../src/tools.rs"]
mod tools;

const RUNS: usize = 7;

fn measure(workload: &str, library: &str, times: usize, mut call: impl FnMut()) {
    call();
    let mut runs: Vec<u128> = (0..RUNS)
        .map(|_| {
            let start = Instant::now();
            for _ in 0..times {
                call();
            }
            start.elapsed().as_nanos() / times as u128
        })
        .collect();
    let all = runs.clone();
    runs.sort();
    println!("{workload} {library} {} {all:?}", runs[RUNS / 2]);
}

fn main() {
    let mut random = tools::Random::new(1);
    for (across, down, side, times) in hashes::SIZES {
        let image = hashes::picture(&mut random, side, side);
        let pixels: Vec<[u8; 4]> = image.chunks_exact(4).map(|p| [p[0], p[1], p[2], p[3]]).collect();
        let rgb: Vec<u8> = image.chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect();
        let (x, y, n) = (across as usize, down as usize, side as usize);
        let name = format!("encode_{across}x{down}_{side}");
        measure(&name, "rattle_blurhash", times, || {
            black_box(rattle_blurhash::encode(across, down, side, side, black_box(&image)).unwrap());
        });
        measure(&name, "blurhash", times, || {
            black_box(blurhash::encode(across, down, side, side, black_box(&image)).unwrap());
        });
        measure(&name, "fast-blurhash", times, || {
            black_box(fast_blurhash::compute_dct(black_box(&pixels), n, n, x, y).into_blurhash());
        });
        measure(&name, "blurhash-core", times, || {
            black_box(blurhash_core::encode(black_box(&rgb), side, side, across, down).unwrap());
        });

        let hash = blurhash::encode(across, down, side, side, &image).unwrap();
        let name = format!("decode_{across}x{down}_{side}");
        measure(&name, "rattle_blurhash", times, || {
            black_box(rattle_blurhash::decode(black_box(&hash), side, side, 1.0).unwrap());
        });
        measure(&name, "blurhash", times, || {
            black_box(blurhash::decode(black_box(&hash), side, side, 1.0).unwrap());
        });
        measure(&name, "fast-blurhash", times, || {
            black_box(fast_blurhash::decode(black_box(&hash), 1.0).unwrap().to_rgba8(n, n));
        });
        measure(&name, "blurhash-core", times, || {
            black_box(blurhash_core::decode(black_box(&hash), side, side, 1.0).unwrap());
        });
    }
}
