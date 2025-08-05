use std::{process, collections::HashMap, thread, time, fs::File, io::{prelude::*, BufReader}};
use clap::{Parser, Subcommand};

use crate::models::teams::Team;

mod models;
mod csv;
mod http;
mod html;
mod errors;

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    GetProgramTeams {
        #[arg(short, long)]
        program_name: String,
        #[arg(short, long, default_value = "assets/programs.csv")]
        file_path: String,
        #[arg(short, long)]
        starting_year: Option<String>,

        #[arg(short, long)]
        output_file: Option<String>
    },
    GetPlayerStats {
        #[arg(short, long)]
        team_id: u32,
        #[arg(short, long)]
        player_name: String,
        #[arg(short, long)]
        input_file: Option<String>,

        #[arg(short, long)]
        output_file: Option<String>
    },
    GetAllTeamPlayerStats {
        #[arg(short, long)]
        team_id: u32,

        #[arg(short, long)]
        output_file: Option<String>
    },
    GetAllProgramTeams {
        #[arg(short, long, default_value = "assets/input.txt")]
        input_file: String,
        #[arg(short, long, default_value = "assets/programs.csv")]
        file_path: String,
        #[arg(short, long)]
        starting_year: Option<String>,
        #[arg(short, long)]
        output_file_prefix: Option<String>
    },
    GetAllProgramPlayerStats {
        #[arg(short, long)]
        input_files: Vec<String>
    },
    GetAllPlayerStats {
        #[arg(short, long)]
        input_file: String,
        #[arg(short, long, default_value = "assets/programs.csv")]
        file_path: String,
        #[arg(short, long)]
        starting_year: Option<String>,
        #[arg(short, long)]
        output_file_prefix: Option<String>
    }
}

fn get_program_map(file_path: &str) -> HashMap<String, models::programs::Program> {
    match csv::parser::parse_and_get_program_map(file_path) {
        Err(err) => {
            println!("error parsing programs: {}", err);
            process::exit(1);
        }
        Ok(map) => map
    }
}

fn get_program_names(file_path: &str) -> Vec<String> {
    let file = File::open(file_path).expect("File not found.");
    let buf = BufReader::new(file);
    buf.lines()
        .map(|line| line.expect("Could not parse line."))
        .collect()
}

async fn get_program_teams_from_map(program_name: &str, starting_year: &Option<String>, output_file: &Option<String>, team_map: &HashMap<String, models::programs::Program>) -> Vec<Team> {
    let program = match team_map.get(program_name) {
        None => {
            println!("Not found.");
            process::exit(1);
        }
        Some(program) => program
    };

    let http_client = match http::client::HttpClient::new() {
        Err(err) => {
            println!("Failed to initialize reqwest client: {}", err);
            process::exit(1);
        }
        Ok(client) => client
    };
    
    let page_body = http_client.get_program_page(&program.program_id);
    let page_body = match page_body.await {
        Err(err) => {
            println!("Request failed. {}", err);
            process::exit(1);
        }
        Ok(body) => body 
    };

    let team_ids = match html::parser::get_teams(&page_body, &program.program_id) {
        Err(err) => {
            println!("error getting team IDs: {}", err);
            process::exit(1)
        }
        Ok(team_ids) => team_ids
    };

    let team_ids = match starting_year {
        Some(s) => team_ids.into_iter()
            .filter(|team| team.year > *s)
            .collect(),
        None => team_ids
    };
    
    match output_file {
        Some(s) => {
            match csv::parser::write_program_teams(&team_ids, &s) {
                Err(err) => {
                    println!("Error writing program teams: {}", err);
                    process::exit(1);
                }
                Ok(_) => println!("Successfully wrote teams to {}", s)
            }
        },
        None => println!("{:?}", team_ids)
    }

    team_ids
}

async fn get_program_teams(program_name: &str, file_path: &str, starting_year: &Option<String>, output_file: &Option<String>) {
    let hash_map =  get_program_map(file_path); 
    
    get_program_teams_from_map(program_name, starting_year, output_file, &hash_map).await;
}

async fn get_all_team_player_stats(team_id: &u32, output_file: &Option<String>) {
   let http_client = match http::client::HttpClient::new() {
       Err(err) => {
           println!("Failed to initialize reqwest client: {}", err);
           process::exit(1);
       }
       Ok(client) => client
   };

   let page_body = http_client.get_team_players_page(team_id);
   let page_body = match page_body.await {
       Err(err) => {
           println!("Request failed. {}", err);
           process::exit(1);
       }
       Ok(body) => body
   };

   let players = match html::parser::get_all_player_stats(&page_body, team_id) {
       Err(err) => {
           println!("Error parsing player statistics: {}", err);
           process::exit(1);
       }
       Ok(body) => body
   };
   
   match output_file {
       Some(s) => {
           match csv::parser::write_player_data(&players, &s) {
                Err(err) => {
                    println!("Error writing player statistics: {}", err);
                    process::exit(1);
                }
                Ok(_) => println!("Successfully wrote player statistics to {}", s)
           }
        },
        None => println!("{:?}", players),
   }
}

async fn get_all_program_player_stats(input_files: &Vec<String>) {
    let sleep_duration = time::Duration::from_secs(5);
    for input_file in input_files {
       let teams = match csv::parser::get_program_teams(input_file) {
           Err(err) => {
               println!("Failed to read teams from input file: {}", err);
               process::exit(1);
           }
           Ok(result) => result
       };

       for team in teams {
           let output_path = format!("{}-{}.csv", team.program_id, team.team_id);
           get_all_team_player_stats(&team.team_id, &Some(output_path)).await;
           thread::sleep(sleep_duration);
       }
    }
}

async fn get_player_stats(team_id: &u32, player_name: &str, input_file: &Option<String>, output_file: &Option<String>) {
    let player = match input_file {
        None => {
            println!("No input file provided, falling back to web scraping.");
            let http_client = match http::client::HttpClient::new() {
                Err(err) => {
                    println!("Failed to initialize reqwest client: {}", err);
                    process::exit(1);
                }
                Ok(client) => client
            };
         
            let page_body = http_client.get_team_players_page(team_id);
            let page_body = match page_body.await {
                Err(err) => {
                    println!("Request failed. {}", err);
                    process::exit(1);
                }
                Ok(body) => body
            };

            let player = match html::parser::get_player_stats(&page_body, player_name, team_id) {
                Err(err) => {
                    println!("Error parsing player statistics: {}", err);
                    process::exit(1);
                }
                Ok(player) => player
            };

            player
        }
        Some(s) => {
            println!("Input file provided, getting data from csv.");
            let player = match csv::parser::get_player_stats(s, team_id, player_name) {
                Err(err) => {
                    println!("Error parsing player statistics: {}", err);
                    process::exit(1);
                }
                Ok(player) => player
            };

            player
            
        }
    };

    match output_file {
        Some(s) => {
            match csv::parser::write_player_data(&vec![player], &s) {
                Err(err) => { 
                    println!("Error writing player statistics: {}", err);
                    process::exit(1);
                }
                Ok(_) => println!("Successfully wrote player statistics to {}", s)
            }
        }
        None => println!("{:?}", player)
    }
}
async fn get_all_program_teams(input_file: &str, file_path: &str, starting_year: &Option<String>, output_file_prefix: &Option<String>) -> HashMap<String, Vec<Team>> {
    // for each of the program_names passed, get a list of teams.  Delay execution between each
    // program.
    let mut result = HashMap::new();
    let sleep_duration = time::Duration::from_secs(5);
    let program_map = get_program_map(file_path);
    let program_names = get_program_names(input_file);
    for program_name in program_names {
        let output_file_path = match output_file_prefix {
            None => Some(String::from(program_name.clone() + ".csv")),
            Some(s) => Some(String::from(s.to_owned() + &program_name + ".csv"))
        };
        let teams = get_program_teams_from_map(&program_name,starting_year, &output_file_path, &program_map).await;
        result.insert(program_name, teams);
        thread::sleep(sleep_duration); 
    }

    result
}

async fn get_all_player_stats(input_file: &str, file_path: &str, starting_year: &Option<String>, output_file_prefix: &Option<String>) {
    // for each program_names passed, get a list of teams, and for each team get the player
    // statistics.
    let program_name_to_teams = get_all_program_teams(input_file, file_path, starting_year, output_file_prefix).await;
    for (program_name, teams) in program_name_to_teams {
        for team in teams {
            println!("Getting player stats for team {:?} in program {:?}", team.team_id, program_name);
            let output_path = format!("{}-{}.csv", team.program_id, team.team_id);
            get_all_team_player_stats(&team.team_id, &Some(output_path)).await;
        }
    }
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    match &cli.command {
        Some(Commands::GetProgramTeams { program_name , file_path, starting_year, output_file}) => {
            let op = get_program_teams(&program_name, &file_path, &starting_year, output_file);
            op.await;
        },
        Some(Commands::GetPlayerStats { team_id, player_name, input_file, output_file}) => {
            let op = get_player_stats(&team_id, &player_name, input_file, output_file);
            op.await;
        },
        Some(Commands::GetAllTeamPlayerStats { team_id , output_file }) => {
            let op = get_all_team_player_stats(&team_id, output_file);
            op.await;
        },
        Some(Commands::GetAllProgramTeams { input_file, file_path, starting_year , output_file_prefix}) => {
            let op = get_all_program_teams(&input_file, &file_path, &starting_year, &output_file_prefix);
            op.await;
        },
        Some(Commands::GetAllProgramPlayerStats { input_files }) => {
            let op = get_all_program_player_stats(&input_files);
            op.await;
        },
        Some(Commands::GetAllPlayerStats { input_file, file_path, starting_year, output_file_prefix }) => {
            let op = get_all_player_stats(input_file, file_path, starting_year, output_file_prefix);
            op.await;
        }
        None => {}
    }
}
