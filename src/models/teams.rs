use serde::{Serialize, Deserialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Team {
    pub program_id: u32,
    pub team_id: u32,
    pub year: String
}

impl Team {}
