use std::{process, collections::HashMap};
use clap::{Parser, Subcommand};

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
        #[arg(short, long, default_value = "assets/teams.csv")]
        file_path: String
    },
    GetPlayerStats {
        #[arg(short, long)]
        team_id: u32,
        #[arg(short, long)]
        player_name: String,
    },
    GetAllPlayerStats {
        #[arg(short, long)]
        team_id: u32
    }
}

async fn get_program_teams(program_name: &str, file_path: &str) {
    let hash_map: HashMap<String, models::programs::Program> = match csv::parser::parse_and_get_program_map(file_path) {
        Err(err) => {
            println!("error parsing programs: {}", err);
            process::exit(1);
        }
        Ok(map) => map
    };
    
    let program = match hash_map.get(program_name) {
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

    let team_ids = match html::parser::get_teams(&page_body) {
        Err(err) => {
            println!("error getting team IDs: {}", err);
            process::exit(1)
        }
        Ok(team_ids) => team_ids
    };

    println!("{:?}", team_ids);


}

async fn get_all_player_stats(team_id: &u32) {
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

   println!("{:?}", players);
}

async fn get_player_stats(team_id: &u32, player_name: &str) {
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
    
    println!("{:?}", player);

}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    match &cli.command {
        Some(Commands::GetProgramTeams { program_name , file_path}) => {
            let op = get_program_teams(&program_name, &file_path);
            op.await;
        },
        Some(Commands::GetPlayerStats { team_id, player_name}) => {
            let op = get_player_stats(&team_id, &player_name);
            op.await;
        },
        Some(Commands::GetAllPlayerStats { team_id }) => {
            let op = get_all_player_stats(&team_id);
            op.await;
        },
        None => {}
    }
}
