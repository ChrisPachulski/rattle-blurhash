//! The unit tests, for both compilers.

use crate::base83;
use crate::{Error, decode, decode_into, encode};

fn picture(width: u32, height: u32) -> Vec<u8> {
    let mut out = Vec::new();
    for y in 0..height {
        for x in 0..width {
            out.push((x * 255 / width) as u8);
            out.push((y * 255 / height) as u8);
            out.push(90u8);
            out.push(255u8);
        }
    }
    out
}

#[test]
fn encodes_four_by_three() {
    let hash = encode(4, 3, 32, 24, picture(32, 24).as_slice()).unwrap();
    assert_eq!(hash.len(), 28);
    assert!(hash.as_str().starts_with('L'));
    let pixels = decode(hash.as_str(), 8, 6, 1.0).unwrap();
    assert_eq!(pixels.len(), 8 * 6 * 4);
    // The gradient survives: red grows to the right, green downwards.
    assert!(pixels[0] < pixels[7 * 4]);
    assert!(pixels[1] < pixels[5 * 8 * 4 + 1]);
}

#[test]
fn refuses_bad_component_counts() {
    let image = picture(4, 4);
    for (x, y) in [(0u32, 3u32), (3, 0), (10, 1), (1, 10)] {
        assert!(matches!(
            encode(x, y, 4, 4, image.as_slice()),
            Err(Error::ComponentsOutOfRange)
        ));
    }
    assert_eq!(encode(1, 1, 4, 4, image.as_slice()).unwrap().len(), 6);
    assert_eq!(encode(9, 9, 4, 4, image.as_slice()).unwrap().len(), 166);
}

#[test]
fn refuses_malformed_hashes() {
    assert!(matches!(decode("LEHV", 4, 4, 1.0), Err(Error::HashTooShort)));
    assert!(matches!(
        decode("LEHV6nWB2yk8pyo0adR*.7kCMdn", 4, 4, 1.0),
        Err(Error::LengthMismatch { expected: 28, actual: 27 })
    ));
    assert!(matches!(
        decode("LEHV6nWB2yk8pyo0adR*.7kCMdn\"", 4, 4, 1.0),
        Err(Error::InvalidBase83(34))
    ));
    assert!(matches!(decode("LEHV6é", 4, 4, 1.0), Err(Error::InvalidAscii)));
    assert_eq!(
        Error::InvalidBase83(34).to_string(),
        "Invalid base83 character: '\"'"
    );
}

/// Writes a number and reads it back. The proof wants to know that both fit.
fn check_base83(value: u32, length: u32, digits: &str) {
    assert!(length <= 5 && digits.len() <= 4);
    let mut text = String::new();
    base83::encode_into(value, length, &mut text);
    assert_eq!(text, digits);
    assert!(matches!(base83::decode(digits.as_bytes()), Ok(back) if back == value));
}

#[test]
fn base83_both_ways() {
    check_base83(6869, 2, "~$");
    check_base83(0, 4, "0000");
    check_base83(82, 1, "~");
    check_base83(83, 2, "10");
    assert!(matches!(base83::decode("€".as_bytes()), Err(0xe2)));
}

#[test]
fn wrong_buffers_are_errors() {
    let image = picture(4, 4);
    assert!(matches!(
        encode(1, 1, 4, 5, image.as_slice()),
        Err(Error::BufferLength { expected: 80, actual: 64 })
    ));
    // The last alpha byte is not read.
    assert!(encode(1, 1, 4, 4, &image[..63]).is_ok());
    assert!(matches!(
        encode(1, 1, u32::MAX, u32::MAX, image.as_slice()),
        Err(Error::ImageTooLarge)
    ));
    let mut pixels = vec![0u8; 15];
    assert!(matches!(
        decode_into(&mut pixels, "00OZZy", 2, 2, 1.0),
        Err(Error::BufferLength { expected: 16, actual: 15 })
    ));
    assert!(matches!(decode("00OZZy", u32::MAX, u32::MAX, 1.0), Err(Error::ImageTooLarge)));
    assert_eq!(decode("00OZZy", 0, 7, 1.0).unwrap().len(), 0);
}
