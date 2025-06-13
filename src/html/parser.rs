use scraper::{Html, Selector};
use std::{error::Error};

use crate::models::teams::Team;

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
