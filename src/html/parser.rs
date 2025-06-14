use scraper::{Html, Selector};
use std::{error::Error, str::FromStr};

use crate::models::{teams::Team, players::{Year, Position, Player}};
use crate::errors::{PlayerNotFoundError, EnumParseError};
    
pub fn get_teams(html: &str) -> Result<Vec<Team>, Box<dyn Error>> {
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

fn cell_contents_to_u32(cell_contents: &str) -> Result<u32, Box<dyn Error>>{
    match cell_contents.trim() {
        "" => Ok(0),
        s => Ok(u32::from_str(s)?)
    }
}

fn row_contents_to_player(cells: Vec<String>, team_id: &u32) -> Result<Player, Box<dyn Error>> {
    let player = Player {
        team: team_id.clone(),
        name: cells[1].trim().to_string(),
        year: Year::from_str(&cells[2].trim())?,
        position: Position::from_str(&cells[3].trim())?,
        games_played: cell_contents_to_u32(&cells[4])?,
        games_started: cell_contents_to_u32(&cells[5])?,
        goals: cell_contents_to_u32(&cells[6])?,
        assists: cell_contents_to_u32(&cells[7])?,
        points: cell_contents_to_u32(&cells[8])?,
        shots: cell_contents_to_u32(&cells[9])?,
        shots_on_goal: cell_contents_to_u32(&cells[10])?,
        ground_balls: cell_contents_to_u32(&cells[11])?,
        turnovers: cell_contents_to_u32(&cells[12])?,
        caused_turnovers: cell_contents_to_u32(&cells[13])?,
        faceoffs_won: cell_contents_to_u32(&cells[14])?,
        faceoffs_taken: cell_contents_to_u32(&cells[15])?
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
    let row_selector = Selector::parse("tr").unwrap();
    let mut res = Vec::new();

    for row in document.select(&row_selector) {
        let name_cell_selector = Selector::parse("td:nth-child(2)").unwrap();
        if let Some(cell) = row.select(&name_cell_selector).next() {
           let text = cell.text().next().unwrap_or("").to_string();
           let cell_selector = Selector::parse("td").unwrap();
           let cells: Vec<String> = row.select(&cell_selector)
               .map(|cell| cell.text().collect::<String>())
               .collect();

            match row_contents_to_player(cells, team_id) {
                Err(e) => (),
                Ok(player) => {
                    res.push(player)
                }
            };
        }
    }

    Ok(res)
}
