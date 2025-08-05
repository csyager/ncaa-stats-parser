use std::str::FromStr;
use serde::{Serialize, Deserialize};

use crate::errors::EnumParseError;

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub enum Year {
    Fr,
    So,
    Jr,
    Sr
}

impl FromStr for Year {
    type Err = EnumParseError;

    fn from_str(input: &str) -> Result<Year, Self::Err> {
        match input {
            "Fr" => Ok(Year::Fr),
            "So" => Ok(Year::So),
            "Jr" => Ok(Year::Jr),
            "Sr" => Ok(Year::Sr),
            _ => Err(EnumParseError)
        }
    }
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub enum Position {
    ATT,
    M,
    D,
    GK,
    LSM,
    FO,
    Unknown
}

impl FromStr for Position {
    type Err = EnumParseError;

    fn from_str(input: &str) -> Result<Position, Self::Err> {
        match input {
            "ATT" => Ok(Position::ATT),
            "M" => Ok(Position::M),
            "D" => Ok(Position::D),
            "GK" => Ok(Position::GK),
            "LSM" => Ok(Position::LSM),
            "FO" => Ok(Position::FO),
            _ => Ok(Position::Unknown)
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Player {
    pub team: u32,
    pub name: String,
    pub year: Year,
    pub position: Position,
    pub games_played: u32,
    pub games_started: u32,
    pub goals: u32,
    pub assists: u32,
    pub points: u32,
    pub shots: u32,
    pub shots_on_goal: u32,
    pub ground_balls: u32,
    pub turnovers: u32,
    pub caused_turnovers: u32,
    pub faceoffs_won: u32,
    pub faceoffs_taken: u32
}
