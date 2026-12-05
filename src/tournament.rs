//! A round robin: every agent plays every other agent, on every starting board, as both
//! X and O. Checkpoint 3: you write `round_robin`.

use std::time::Duration;

use crate::agent::Agent;
use crate::board::Board;
use crate::game::{play_game, Outcome};
use crate::player::Player;

/// One agent's line in the standings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Standing {
    pub name: String,
    pub wins: u32,
    pub draws: u32,
    pub losses: u32,
}

impl Standing {
    pub fn new(name: String) -> Standing {
        Standing { name, wins: 0, draws: 0, losses: 0 }
    }

    /// Three for a win, one for a draw.
    pub fn points(&self) -> u32 {
        3 * self.wins + self.draws
    }

    pub fn games(&self) -> u32 {
        self.wins + self.draws + self.losses
    }
}

/// Play every ordered pair of agents on every board in `boards`, the first of the pair as
/// X. Each game is recorded in both agents' standings. Returns the standings sorted by
/// points, highest first, with ties broken by name.
pub fn round_robin(
    agents: &[Box<dyn Agent>],
    boards: &[Board],
    time_limit: Duration,
) -> Vec<Standing> {
    // Create one standing for each agent
    let mut standings = Vec::new();

    for agent in agents {
        standings.push(Standing::new(agent.name()));
    }

    // Play every agent against every other agent
    for i in 0..agents.len() {
        for j in 0..agents.len() {
            // Skip games against the same agent
            if i == j {
                continue;
            }

            // Play on every starting board
            for board in boards {
                let result = play_game(
                    &*agents[i],
                    &*agents[j],
                    board,
                    time_limit,
                    false,
                );

                // Record results for both agents
                match result.outcome {
                    Outcome::Win(Player::X) => {
                        standings[i].wins += 1;
                        standings[j].losses += 1;
                    }
                    Outcome::Win(Player::O) => {
                        standings[j].wins += 1;
                        standings[i].losses += 1;
                    }
                    Outcome::Draw => {
                        standings[i].draws += 1;
                        standings[j].draws += 1;
                    }
                }
            }
        }
    }

    // Sort by points, then alphabetically
    for i in 0..standings.len() {
        for j in 0..standings.len() - 1 {
            if standings[j].points() < standings[j + 1].points()
                || (standings[j].points() == standings[j + 1].points()
                    && standings[j].name > standings[j + 1].name)
            {
                let temp = standings[j].clone();
                standings[j] = standings[j + 1].clone();
                standings[j + 1] = temp;
            }
        }
    }

    // Return the final standings
    standings
}
/// Print standings as a table.
pub fn print_standings(standings: &[Standing]) {
    let width = standings.iter().map(|s| s.name.len()).max().unwrap_or(4).max(4);
    println!("{:>3}  {:<width$}  {:>6}  {:>4}  {:>5}  {:>6}", "#", "Name", "Points", "Wins", "Draws", "Losses");
    for (rank, s) in standings.iter().enumerate() {
        println!(
            "{:>3}  {:<width$}  {:>6}  {:>4}  {:>5}  {:>6}",
            rank + 1, s.name, s.points(), s.wins, s.draws, s.losses
        );
    }
}
