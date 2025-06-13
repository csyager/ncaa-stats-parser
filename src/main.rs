use std::{process, collections::HashMap};
use clap::{Parser, Subcommand};

mod models;
mod csv;
mod http;
mod html;


#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    ParseTeams {
        #[arg(short, long)]
        team_name: String,
        #[arg(short, long)]
        file_path: String
    }
}

async fn parse_team_info(team_name: &str, file_path: &str) {
    let hash_map: HashMap<String, models::programs::Program> = match csv::parser::parse_and_get_program_map(file_path) {
        Err(err) => {
            println!("error parsing programs: {}", err);
            process::exit(1);
        }
        Ok(map) => map
    };
    println!("team name: {}", team_name);
    
    let virginia_program = match hash_map.get(team_name) {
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
    
    let virginia_page_body = http_client.get_program_page(&virginia_program.program_id);
    let virginia_page_body = match virginia_page_body.await {
        Err(err) => {
            println!("Request failed. {}", err);
            process::exit(1);
        }
        Ok(body) => body 
    };

    let virginia_team_ids = match html::parser::get_teams(&virginia_page_body) {
        Err(err) => {
            println!("error getting team IDs: {}", err);
            process::exit(1)
        }
        Ok(team_ids) => team_ids
    };

    println!("{:?}", virginia_team_ids);


}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    match &cli.command {
        Some(Commands::ParseTeams { team_name , file_path}) => {
            let op = parse_team_info(&team_name, &file_path);
            op.await;
        }
        None => {}
    }

    
}
