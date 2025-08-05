# ncaa-stats-parser

## Usage
Use this tool to aggregate data in csv format, scraped from the NCAA statistics website.

### Commands
* `get-program-teams` - Given a program name (ex., "Virginia"), a CSV filepath mapping program name to program ID, optionally a starting year and output file, get a list of teams, mapped from the team ID to the year it represents.
* `get-player-stats` - Given a player name and a team ID, and optionally an input and output file, get the player's statistics for that team (a program + year pair).
* `get-all-player-stats` - Given a team ID, get the statistics of all the players on that team (a program + year pair).

## Important URLs:
* `https://stats.ncaa.org/teams/history/MLA/<program_id>` - Team history.  This page can be used to get links to each season's team, which contains stats for each player.
* `https://stats.ncaa.org/teams/<team_id>/season_to_date_stats` - player stats page, `team_id` can be found from the team history page.
