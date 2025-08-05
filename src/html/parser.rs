use scraper::{Html, Selector, ElementRef};
use std::{error::Error, str::FromStr, collections::HashMap};

use crate::models::{teams::Team, players::{Year, Position, Player}};
use crate::errors::PlayerNotFoundError;
    
pub fn get_teams(html: &str, program_id: &u32) -> Result<Vec<Team>, Box<dyn Error>> {
    let document = Html::parse_document(html);
    let row_selector = Selector::parse("tr").unwrap();
    let mut res = Vec::new();

    for row in document.select(&row_selector) {
        let link_selector = Selector::parse("td:first-child a").unwrap();
        if let Some(link) = row.select(&link_selector).next() {
            if let Some(href) = link.value().attr("href") {
                let text = link.text().next().unwrap_or("").to_string();
                if let Some(index) = href.rfind('/') {
                    let id = &href[index + 1..];
                    match id.trim().parse::<u32>() {
                        Ok(number) => {
                            let team = Team {
                                program_id: program_id.clone(),
                                team_id: number,
                                year: text
                            };
                            res.push(team)
                        }
                        Err(_) => ()
                    }
                }
            }
        }
    }
    Ok(res)
}

fn cell_contents_to_u32(cell_contents: String) -> Result<u32, Box<dyn Error>>{
    match cell_contents.trim() {
        "" => Ok(0),
        s => Ok(u32::from_str(s)?)
    }
}

// parses the table header to get a mapping of statistic names to column numbers
fn get_columns_for_statistics(header: &ElementRef<>) -> HashMap<String, usize> {
    let cell_selector = Selector::parse("th").unwrap();
    let cells: Vec<String> = header.select(&cell_selector)
        .map(|cell| cell.text().collect::<String>())
        .collect();

    let result = cells.into_iter()
        .enumerate()
        .map(|(index, value) | (value, index))
        .collect();
    result
}


fn get_cell_contents(cells: &Vec<String>, column_number_opt: Option<&usize>) -> String {
    match column_number_opt {
        None => String::new(),
        Some(col_number) => cells[*col_number].clone()
    }
}


fn row_contents_to_player(cells: &Vec<String>, team_id: &u32, statistic_to_column_number: &HashMap<String, usize>) -> Result<Player, Box<dyn Error>> {

    let player = Player {
        team: team_id.clone(),
        name: get_cell_contents(cells, statistic_to_column_number.get("Player")).trim().to_string(),
        year: Year::from_str(get_cell_contents(cells, statistic_to_column_number.get("Yr")).trim())?,
        position: Position::from_str(get_cell_contents(cells, statistic_to_column_number.get("Pos")).trim())?,
        games_played: cell_contents_to_u32(get_cell_contents(cells, statistic_to_column_number.get("GP")))?,
        games_started: cell_contents_to_u32(get_cell_contents(cells, statistic_to_column_number.get("GS")))?,
        goals: cell_contents_to_u32(get_cell_contents(cells, statistic_to_column_number.get("Goals")))?,
        assists: cell_contents_to_u32(get_cell_contents(cells, statistic_to_column_number.get("Assists")))?,
        points: cell_contents_to_u32(get_cell_contents(cells, statistic_to_column_number.get("Points")))?,
        shots: cell_contents_to_u32(get_cell_contents(cells, statistic_to_column_number.get("Shots")))?,
        shots_on_goal: cell_contents_to_u32(get_cell_contents(cells, statistic_to_column_number.get("SOG")))?,
        ground_balls: cell_contents_to_u32(get_cell_contents(cells, statistic_to_column_number.get("GB")))?,
        turnovers: cell_contents_to_u32(get_cell_contents(cells, statistic_to_column_number.get("TO")))?,
        caused_turnovers: cell_contents_to_u32(get_cell_contents(cells, statistic_to_column_number.get("CT")))?,
        faceoffs_won: cell_contents_to_u32(get_cell_contents(cells, statistic_to_column_number.get("FO Won")))?,
        faceoffs_taken: cell_contents_to_u32(get_cell_contents(cells, statistic_to_column_number.get("FOs Taken")))?,
    };

    Ok(player)
}

pub fn get_player_stats(html: &str, player_name: &str, team_id: &u32) -> Result<Player, Box<dyn Error>> {
    let players = get_all_player_stats(html, team_id).unwrap();
    for player in players {
        if player.name == player_name {
            return Ok(player)
        }
    }

    Err(Box::new(PlayerNotFoundError(String::from(player_name))))

}


pub fn get_all_player_stats(html: &str, team_id: &u32) -> Result<Vec<Player>, Box<dyn Error>> {
    let document = Html::parse_document(html);
    let header_selector = Selector::parse("thead").unwrap();
    let header = document.select(&header_selector).next().unwrap();
    let statistic_to_column_number = get_columns_for_statistics(&header);

    let row_selector = Selector::parse("tr").unwrap();
    let mut res = Vec::new();

    for row in document.select(&row_selector) {
        let name_cell_selector = Selector::parse("td:nth-child(2)").unwrap();
        if let Some(_) = row.select(&name_cell_selector).next() {
           let cell_selector = Selector::parse("td").unwrap();
           let cells: Vec<String> = row.select(&cell_selector)
               .map(|cell| cell.text().collect::<String>())
               .collect();

            // skip totals columns at the bottom
            if cells[0].trim() != "-" {
                match row_contents_to_player(&cells, team_id, &statistic_to_column_number) {
                    // If a players data can't be parsed, log it but don't panic
                    Err(e) => println!("Error parsing player: {}. Continuing...", e),
                    Ok(player) => {
                        res.push(player)
                    }
                };
            }
        }
    }

    Ok(res)
}
