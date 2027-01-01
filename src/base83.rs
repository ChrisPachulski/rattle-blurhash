use crate::Error;

static CHARACTERS: &[u8; 83] =
    b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz#$%*+,-.:;=?@[]^_{|}~";
static CHARACTERS_INV: [u8; 127] = [
    127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127,
    127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 62, 63,
    64, 127, 127, 127, 127, 65, 66, 67, 68, 69, 127, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 70, 71, 127,
    72, 127, 73, 74, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28,
    29, 30, 31, 32, 33, 34, 35, 75, 127, 76, 77, 78, 127, 36, 37, 38, 39, 40, 41, 42, 43, 44,
    45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 79, 80, 81, 82,
];
const CHARACTERS_INV_INVALID: u8 = 127;

pub fn encode_into(value: u32, length: u32, s: &mut String) {
    for i in 1..=length {
        let digit: u32 = (value / u32::pow(83, length - i)) % 83;
        s.push(CHARACTERS[digit as usize] as char);
    }
}

pub fn decode(str: &str) -> Result<u64, Error> {
    // log_83(2^64) = 10.03
    if str.len() > 10 {
        panic!("base83::decode can only process strings up to 10 characters");
    }
    let mut value = 0;

    for byte in str.as_bytes() {
        if *byte as usize >= CHARACTERS_INV.len() {
            return Err(Error::InvalidBase83(*byte));
        }
        let digit = CHARACTERS_INV[*byte as usize];
        if digit == CHARACTERS_INV_INVALID {
            return Err(Error::InvalidBase83(*byte));
        }
        value = value * 83 + digit as u64;
    }

    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::{decode, encode_into};

    fn encode(value: u32, length: u32) -> String {
        let mut s = String::new();
        encode_into(value, length, &mut s);
        s
    }

    #[test]
    fn encode83() {
        let str = encode(6869, 2);
        assert_eq!(str, "~$");
    }

    #[test]
    fn decode83() {
        let v = decode("~$").unwrap();
        assert_eq!(v, 6869);
    }

    #[test]
    fn decode83_too_large() {
        assert!(decode("€").is_err());
    }
}
