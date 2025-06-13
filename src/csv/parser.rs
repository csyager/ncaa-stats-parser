use std::{error::Error, io, collections::HashMap, fs::File};
use crate::models::programs::Program;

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

pub fn parse_and_get_program_map(file_path: &str) -> Result<HashMap<String, Program>, Box<dyn Error>> {
    let program_list = parse_programs(file_path).expect("Failed to parse program list from input.");
    Ok(get_program_map(program_list).expect("Failed to serialize program list to map structure."))
}
