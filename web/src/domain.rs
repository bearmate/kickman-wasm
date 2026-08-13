#![allow(unused)]

use std::collections::HashMap;

use serde::Deserialize;

pub type Error = anyhow::Error;
pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Position {
    Goalkeeper,
    Defender,
    Midfielder,
    Forward,
}

#[derive(Debug, Clone)]
pub struct Player {
    pub id: String,
    pub last_name: String,
    pub first_name: String,
    pub position: Position,
    pub club: String,
    pub price: usize,
}

#[derive(Debug, Clone, Default)]
pub struct Team {
    pub goalkeeper: [Option<Player>; 1],
    pub defender: [Option<Player>; 3],
    pub midfielder: [Option<Player>; 5],
    pub forward: [Option<Player>; 2],

    pub reserve_goalkeeper: Option<Player>,
    pub reserve_defender: Option<Player>,
    pub reserve_midfielder: Option<Player>,
    pub reserve_forward: Option<Player>,
}

impl Team {
    fn starting_players(&self) -> impl Iterator<Item = Option<&Player>> {
        self.goalkeeper
            .iter()
            .map(|player| player.as_ref())
            .chain(self.defender.iter().map(|player| player.as_ref()))
            .chain(self.midfielder.iter().map(|player| player.as_ref()))
            .chain(self.forward.iter().map(|player| player.as_ref()))
    }

    fn reserve_fieldplayers(&self) -> impl Iterator<Item = Option<&Player>> {
        [
            self.reserve_defender.as_ref(),
            self.reserve_midfielder.as_ref(),
            self.reserve_forward.as_ref(),
        ]
        .into_iter()
    }

    fn players_wo_rg(&self) -> impl Iterator<Item = Option<&Player>> {
        self.starting_players().chain(self.reserve_fieldplayers())
    }

    fn players(&self) -> impl Iterator<Item = Option<&Player>> {
        self.players_wo_rg()
            .chain(std::iter::once(self.reserve_goalkeeper.as_ref()))
    }

    pub fn count(&self) -> usize {
        self.players().filter_map(|player| player).count()
    }

    pub fn price(&self) -> usize {
        self.players().fold(0, |acc, player| {
            acc + player.map_or(0, |player| player.price)
        })
    }

    pub fn unavailable_clubs(&self) -> Vec<String> {
        let mut map: HashMap<&String, usize> = HashMap::new();
        for player in self.players_wo_rg().filter_map(|player| player) {
            *map.entry(&player.club).or_default() += 1;
        }

        map.into_iter()
            .filter_map(|(club, count)| if count >= 3 { Some(club.clone()) } else { None })
            .collect()
    }
}

pub async fn load_players() -> Result<Vec<Player>> {
    const CSV: &'static str = "";

    let mut reader = csv::ReaderBuilder::new()
        .delimiter(b';')
        .from_reader(CSV.as_bytes());

    #[derive(Debug, Deserialize)]
    struct CsvPlayer {
        #[serde(rename = "ID")]
        id: String,
        #[serde(rename = "Vorname")]
        first_name: String,
        #[serde(rename = "Nachname")]
        last_name: String,
        #[serde(rename = "Angezeigter Name (kurz)")]
        _short_name: String,
        #[serde(rename = "Angezeigter Name")]
        _display_name: String,
        #[serde(rename = "Verein")]
        club: String,
        #[serde(rename = "Position")]
        position: String,
        #[serde(rename = "Marktwert")]
        price: usize,
        #[serde(rename = "Punkte")]
        _points: isize,
        #[serde(rename = "Notendurchschnitt")]
        _grade: f32,
    }

    let mut iter = reader.deserialize::<CsvPlayer>();

    let mut players = Vec::new();
    while let Some(player) = iter.next() {
        players.push(player.map(|player| Player {
            id: player.id,
            last_name: player.last_name,
            first_name: player.first_name,
            position: match player.position.as_str() {
                "GOALKEEPER" => Position::Goalkeeper,
                "DEFENDER" => Position::Defender,
                "MIDFIELDER" => Position::Midfielder,
                "FORWARD" => Position::Forward,
                _ => panic!("Unknown position"),
            },
            club: player.club,
            price: player.price,
        })?);
    }

    players.sort_by(|lhs, rhs| {
        (lhs.last_name.clone() + &lhs.first_name).cmp(&(rhs.last_name.clone() + &rhs.first_name))
    });

    Ok(players)
}

pub async fn load_team() -> Result<Team> {
    Ok(Team::default())
}
