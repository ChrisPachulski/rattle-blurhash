// Written by twins.pl from src/hash.rt: change that one.
//! The numbers in a hash, before any of them is a colour.

use crate::base83;
use crate::error::Error;

pub struct Hash {
    /// The counts of columns and rows: one less than the first, and nine times one less than the second.
    pub size: u32,
    pub maximum: u32,
    pub dc: u32,
    pub ac: Vec<u32>,
}

/// The hash with these numbers in it.
pub fn write(size: u32, maximum: u32, dc: u32, ac: &[u32]) -> String {
    let mut text = String::new();
    base83::encode_into(size, 1, &mut text);
    base83::encode_into(maximum, 1, &mut text);
    base83::encode_into(dc, 4, &mut text);
    for &value in ac {
        base83::encode_into(value, 2, &mut text);
    }
    text
}

/// The numbers in a hash, or why this is none.
pub fn read(text: &str) -> Result<Hash, Error> {
    let bytes = text.as_bytes();
    for &byte in bytes {
        if byte >= 128 {
            return Err(Error::InvalidAscii);
        }
    }
    if bytes.len() < 6 {
        return Err(Error::HashTooShort);
    }
    let size = match base83::decode(&bytes[..1]) {
        Ok(size) => size,
        Err(byte) => return Err(Error::InvalidBase83(byte)),
    };
    let expected = 4 + 2 * (size % 9 + 1) as usize * (size / 9 + 1) as usize;
    if bytes.len() != expected {
        return Err(Error::LengthMismatch { expected, actual: bytes.len() });
    }
    let maximum = match base83::decode(&bytes[1..2]) {
        Ok(maximum) => maximum,
        Err(byte) => return Err(Error::InvalidBase83(byte)),
    };
    let dc = match base83::decode(&bytes[2..6]) {
        Ok(dc) => dc,
        Err(byte) => return Err(Error::InvalidBase83(byte)),
    };
    let mut ac = Vec::new();
    let mut at = 6;
    while at < bytes.len() {
        let value = match base83::decode(&bytes[at..at + 2]) {
            Ok(value) => value,
            Err(byte) => return Err(Error::InvalidBase83(byte)),
        };
        ac.push(value);
        at += 2;
    }
    Ok(Hash { size, maximum, dc, ac })
}
