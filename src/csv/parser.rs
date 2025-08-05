use std::{error::Error, collections::HashMap, fs::File};
use crate::models::{programs::Program, players::Player, teams::Team};
use crate::errors::PlayerNotFoundError;

fn parse_programs(file_path: &str) -> Result<Vec<Program>, Box<dyn Error>> {
    let file = File::open(file_path)?;
    let mut rdr = csv::Reader::from_reader(file);
    let mut vec: Vec<Program> = Vec::new();
    for result in rdr.deserialize() {
        let program: Program = result?;
        vec.push(program);
    }
    println!("Parsed programs list.");
    Ok(vec)
}

fn get_program_map(program_list: Vec<Program>) -> Result<HashMap<String, Program>, Box<dyn Error>> {
    let mut program_map: HashMap<String, Program> = HashMap::new();

    for program in program_list {
        program_map.insert(program.program_name.clone(), program);
    }

    println!("Serialized programs list into map.");
    Ok(program_map)

}

pub fn get_player_stats(file_path: &str, team_id: &u32, player_name: &str) -> Result<Player, Box<dyn Error>> {
    let file = File::open(file_path)?;
    let mut rdr = csv::Reader::from_reader(file);
    for result in rdr.deserialize() {
        let player: Player = result?;
        if player.team == *team_id && player.name == player_name {
            return Ok(player)
        }
    }
    Err(Box::new(PlayerNotFoundError(String::from(player_name))))
}

pub fn parse_and_get_program_map(file_path: &str) -> Result<HashMap<String, Program>, Box<dyn Error>> {
    let program_list = parse_programs(file_path).expect("Failed to parse program list from input.");
    Ok(get_program_map(program_list).expect("Failed to serialize program list to map structure."))
}

pub fn write_player_data(players: &Vec<Player>, output_path: &str) -> Result<(), Box<dyn Error>> {
   let mut wtr = csv::Writer::from_path(output_path)?;
   
   for player in players {
       wtr.serialize(player)?;
   }

   wtr.flush()?;

   Ok(())
}

pub fn write_program_teams(teams: &Vec<Team>, output_path: &str) -> Result<(), Box<dyn Error>> {
    let mut wtr = csv::Writer::from_path(output_path)?;

    for team in teams {
        wtr.serialize(team)?;
    }

    wtr.flush()?;

    Ok(())
}

pub fn get_program_teams(file_path: &str) -> Result<Vec<Team>, Box<dyn Error>> {
    let mut res = Vec::new();
    let file = File::open(file_path)?;
    let mut rdr = csv::Reader::from_reader(file);
    for result in rdr.deserialize() {
        let team: Team = result?;
        res.push(team);
    }
    Ok(res)
}
