pub struct HttpClient {
    client: reqwest::Client
}

impl HttpClient {

    pub fn new() -> Result<Self, reqwest::Error> {
        let client = reqwest::Client::new();
        Ok(HttpClient { client })
    }

    pub async fn get_program_page(&self, program_id: &u32) -> Result<String, reqwest::Error> {
        let res = self.client.get(format!("https://stats.ncaa.org/teams/history/MLA/{}", program_id.to_string()))
            .send()
            .await?
            .text()
            .await?;
        Ok(res)
    }

    pub async fn get_team_players_page(&self, team_id: &u32) -> Result<String, reqwest::Error> {
        let res = self.client.get(format!("https://stats.ncaa.org/teams/{}/season_to_date_stats", team_id.to_string()))
            .send()
            .await?
            .text()
            .await?;
        Ok(res)
    }
}
