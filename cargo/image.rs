// Written by twins.pl from src/image.rt: change that one.
//! Between pixels and the numbers in a hash.
//!
//! Each sum adds the same floats in the same order as the original's, so the results are the same to the
//! last bit. What differs is that eight sums run at once.

use crate::error::Error;
use crate::hash::{self, Hash};
use crate::lanes::widened;
use crate::lanes::{Lanes, all, lanes};
use crate::tables::SRGB_TO_LINEAR;
use crate::util::{
    ac_decode, ac_encode, dc_decode, dc_encode, decoding_cosine, encoding_cosine, linear_to_srgb_lanes, maximum,
    product, quantised_maximum, scaled,
};

/// The bytes of a picture of this size, if they can be in memory.
fn bytes_for(width: u32, height: u32) -> Option<usize> {
    let pixels = width as u64 * height as u64;
    if pixels < 0x2000_0000_0000_0000 { Some(4 * pixels as usize) } else { None }
}

/// Calculates the blurhash for an image using the given x and y component counts.
pub fn encode(
    components_x: u32,
    components_y: u32,
    width: u32,
    height: u32,
    rgba_image: &[u8],
) -> Result<String, Error> {
    if components_x < 1 || components_x > 9 || components_y < 1 || components_y > 9 {
        return Err(Error::ComponentsOutOfRange);
    }
    // The original reads no further than the last colour, so the last alpha may be missing.
    let bytes = match bytes_for(width, height) {
        Some(bytes) => bytes,
        None => return Err(Error::ImageTooLarge),
    };
    if bytes > rgba_image.len() + 1 {
        return Err(Error::BufferLength { expected: bytes, actual: rgba_image.len() });
    }

    let colors = factors(components_x, components_y, width, height, rgba_image);
    let count = (components_x * components_y) as usize;
    let quantised = quantised_maximum(&colors[1..count]);
    let most = if count == 1 { 1.0 } else { maximum(quantised) };
    let mut ac = Vec::new();
    let mut i = 1;
    while i < count {
        ac.push(ac_encode(colors[i], most));
        i += 1;
    }
    Ok(hash::write(components_x - 1 + (components_y - 1) * 9, quantised, dc_encode(colors[0]), &ac))
}

/// How much of each component the picture has. What follows the last component is left over.
fn factors(components_x: u32, components_y: u32, width: u32, height: u32, image: &[u8]) -> Vec<[f32; 3]> {
    let cosines_x = encoding_cosines(components_x, width);
    let cosines_y = encoding_cosines(components_y, height);
    let mut out = Vec::new();
    let mut first = 0;
    while first < components_x * components_y {
        let across = by_place(&cosines_x, components_x, 1, first, width);
        let down = by_place(&cosines_y, components_y, components_x, first, height);
        let [red, green, blue] = sums(&across, &down, image);
        let mut lane = 0;
        while lane < 8 {
            let is_first = first + lane as u32 == 0;
            out.push([
                scaled(red[lane], is_first, width, height),
                scaled(green[lane], is_first, width, height),
                scaled(blue[lane], is_first, width, height),
            ]);
            lane += 1;
        }
        first += 8;
    }
    out
}

/// The cosines of the first component at each place on a side, then those of the next one.
fn encoding_cosines(components: u32, side: u32) -> Vec<f32> {
    let mut out = Vec::new();
    for component in 0..components {
        for place in 0..side {
            out.push(encoding_cosine(component, place, side));
        }
    }
    out
}

/// For each place on a side, the cosines of eight components from `first` on. A component's number on this
/// side is what is left of its number over `unit`, by `components`.
fn by_place(cosines: &[f32], components: u32, unit: u32, first: u32, side: u32) -> Vec<Lanes> {
    let mut starts = [0usize; 8];
    for lane in 0..8 {
        starts[lane] = ((first + lane as u32) / unit % components) as usize * side as usize;
    }
    let mut out = Vec::new();
    for place in 0..side {
        let mut values = [0.0f32; 8];
        for lane in 0..8 {
            values[lane] = cosines[starts[lane] + place as usize];
        }
        out.push(lanes(values));
    }
    out
}

// The picture's red, green and blue, each times these cosines.
widened! {
fn sums(across: &[Lanes], down: &[Lanes], image: &[u8]) -> [[f32; 8]; 3] {
    let (mut red, mut green, mut blue) = (all(0.0), all(0.0), all(0.0));
    let mut at = 0;
    for &row in down {
        for &column in across {
            let basis = column.times(row);
            red = red.plus(basis.times(all(SRGB_TO_LINEAR[image[at] as usize])));
            green = green.plus(basis.times(all(SRGB_TO_LINEAR[image[at + 1] as usize])));
            blue = blue.plus(basis.times(all(SRGB_TO_LINEAR[image[at + 2] as usize])));
            at += 4;
        }
    }
    [red.values(), green.values(), blue.values()]
}
}

/// Decodes the given blurhash to an image of the specified size into an existing buffer.
///
/// The punch parameter can be used to de- or increase the contrast of the
/// resulting image.
pub fn decode_into(
    pixels: &mut [u8],
    blurhash: &str,
    width: u32,
    height: u32,
    punch: f32,
) -> Result<(), Error> {
    let hash = match hash::read(blurhash) {
        Ok(hash) => hash,
        Err(error) => return Err(error),
    };
    let bytes = match bytes_for(width, height) {
        Some(bytes) => bytes,
        None => return Err(Error::ImageTooLarge),
    };
    if bytes != pixels.len() {
        return Err(Error::BufferLength { expected: bytes, actual: pixels.len() });
    }
    draw(pixels, &hash, width, height, punch);
    Ok(())
}

/// Decodes the given blurhash to an image of the specified size.
///
/// The punch parameter can be used to de- or increase the contrast of the
/// resulting image.
pub fn decode(blurhash: &str, width: u32, height: u32, punch: f32) -> Result<Vec<u8>, Error> {
    let hash = match hash::read(blurhash) {
        Ok(hash) => hash,
        Err(error) => return Err(error),
    };
    let bytes = match bytes_for(width, height) {
        Some(bytes) => bytes,
        None => return Err(Error::ImageTooLarge),
    };
    let mut pixels = vec![0u8; bytes];
    draw(&mut pixels, &hash, width, height, punch);
    Ok(pixels)
}

/// The cosines of one component at each place on a side, eight places at a time.
fn decoding_cosines(component: u32, side: u32) -> Vec<Lanes> {
    let side_length = side as usize;
    let mut out = Vec::new();
    for cell in 0..(side_length + 7) / 8 {
        let mut values = [0.0f32; 8];
        for lane in 0..8 {
            let place = 8 * cell + lane;
            if place < side_length {
                values[lane] = decoding_cosine(component, place as u32, side);
            }
        }
        out.push(lanes(values));
    }
    out
}

widened! {
fn draw(pixels: &mut [u8], hash: &Hash, width: u32, height: u32, punch: f32) {
    let columns = (hash.size % 9 + 1) as usize;
    let rows = (hash.size / 9 + 1) as usize;
    let most = product(maximum(hash.maximum), punch);
    let mut colors = Vec::new();
    colors.push(splatted(dc_decode(hash.dc)));
    for &value in &hash.ac {
        colors.push(splatted(ac_decode(value, most)));
    }
    let mut across = Vec::new();
    for column in 0..columns {
        across.push(decoding_cosines(column as u32, width));
    }

    let mut start = 0;
    for y in 0..height {
        let mut down = Vec::new();
        for row in 0..rows {
            down.push(all(decoding_cosine(row as u32, y, height)));
        }
        let mut x = 0;
        while x < width as usize {
            let [red, green, blue] = block(&colors, &across, &down, x / 8);
            let bytes = interleaved(
                linear_to_srgb_lanes(red),
                linear_to_srgb_lanes(green),
                linear_to_srgb_lanes(blue),
            );
            let left = 4 * (width as usize - x);
            let count = if left < 32 { left } else { 32 };
            let at = start + 4 * x;
            pixels[at..at + count].copy_from_slice(&bytes[..count]);
            x += 8;
        }
        start += 4 * width as usize;
    }
}
}

/// Eight pixels of a row: red, green and blue.
#[inline(always)]
fn block(colors: &[[Lanes; 3]], across: &[Vec<Lanes>], down: &[Lanes], place: usize) -> [Lanes; 3] {
    let (mut red, mut green, mut blue) = (all(0.0), all(0.0), all(0.0));
    let mut at = 0;
    for &row in down {
        for column in across {
            let basis = column[place].times(row);
            let [r, g, b] = colors[at];
            red = red.plus(r.times(basis));
            green = green.plus(g.times(basis));
            blue = blue.plus(b.times(basis));
            at += 1;
        }
    }
    [red, green, blue]
}

/// Eight pixels, which nothing shines through.
#[inline(always)]
fn interleaved(red: [u8; 8], green: [u8; 8], blue: [u8; 8]) -> [u8; 32] {
    let mut bytes = [255u8; 32];
    for lane in 0..8 {
        bytes[4 * lane] = red[lane];
        bytes[4 * lane + 1] = green[lane];
        bytes[4 * lane + 2] = blue[lane];
    }
    bytes
}

fn splatted(color: [f32; 3]) -> [Lanes; 3] {
    let [red, green, blue] = color;
    [all(red), all(green), all(blue)]
}
