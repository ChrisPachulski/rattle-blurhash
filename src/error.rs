use std::fmt;

#[derive(Debug)]
pub enum Error {
    HashTooShort,
    LengthMismatch { expected: usize, actual: usize },
    InvalidAscii,
    InvalidBase83(u8),
    ComponentsOutOfRange,
    /// The pixel buffer is not one for the width and height. The original panics.
    BufferLength { expected: usize, actual: usize },
    /// The width and height ask for more bytes than memory has. The original panics.
    ImageTooLarge,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let message = match self {
            Error::HashTooShort => "blurhash must be at least 6 characters long".to_string(),
            Error::LengthMismatch { expected, actual } => format!(
                "blurhash length mismatch: length is {} but it should be {}",
                actual, expected
            ),
            Error::InvalidBase83(byte) => format!("Invalid base83 character: {:?}", *byte as char),
            Error::InvalidAscii => "blurhash must be valid ASCII".into(),
            Error::ComponentsOutOfRange => "blurhash must have between 1 and 9 components".into(),
            Error::BufferLength { expected, actual } => format!(
                "pixel buffer length mismatch: length is {} but it should be {}",
                actual, expected
            ),
            Error::ImageTooLarge => "image is too large".into(),
        };
        write!(f, "{}", message)
    }
}

impl std::error::Error for Error {}
