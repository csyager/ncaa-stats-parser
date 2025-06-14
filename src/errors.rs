use std::{error::Error, fmt};

#[derive(Debug, Clone)]
pub struct PlayerNotFoundError(pub String);

impl fmt::Display for PlayerNotFoundError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Player {} not found", self.0)
    }
}

impl Error for PlayerNotFoundError {}

#[derive(Debug, PartialEq)]
pub struct EnumParseError;

impl fmt::Display for EnumParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Could not parse enum value")
    }
}

impl Error for EnumParseError {}
