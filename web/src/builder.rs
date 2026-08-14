use std::collections::HashMap;

use api::league::{LeaguePlayer, Player, Position, TeamPlayer, UserLeague};
use iced::{
    Alignment, Color, Element, Length, Task,
    widget::{
        bottom_right, button, column, container, responsive, row, rule, scrollable, stack, text,
    },
};
use web_sys::js_sys;

fn slot_pos(slot: u8) -> Position {
    match slot {
        1 | 15 => Position::Goalkeeper,
        2..=4 | 14 => Position::Defender,
        5..=9 | 13 => Position::Midfielder,
        10..=11 | 12 => Position::Midfielder,
        _ => panic!("Invalid slot"),
    }
}

#[derive(Debug, Clone)]
pub(crate) enum Message {
    // UI interaction
    TeamSlotSelected(Option<u8>),
    LeagueSelected(String),
    PlayerSelected(usize),

    // Domain info loading
    DomainError(String),
    LeaguesLoaded(Vec<UserLeague>),
    TeamLoaded(Vec<TeamPlayer>),
    PlayersLoaded(Vec<LeaguePlayer>),

    TeamChanged,
}

#[derive(Debug)]
pub struct Builder {
    season: usize,
    round: u8,

    // UI state
    selected_slot: Option<u8>,
    selected_league: Option<String>,

    // Domain state
    error: Option<String>,
    leagues: Vec<String>,
    teams: HashMap<String, String>,
    team: [Option<Player>; 15],
    players: Vec<LeaguePlayer>,

    price: usize,
    unavailable_clubs: Vec<String>,
}

impl Builder {
    pub fn init() -> (Self, Task<Message>) {
        let builder = Builder {
            season: js_sys::Date::new_0().get_full_year() as usize, // TODO
            round: 1,                                               // TODO
            selected_slot: None,
            selected_league: None,
            error: None,
            leagues: Vec::new(),
            teams: HashMap::new(),
            team: Default::default(),
            players: Vec::new(),
            price: 0,
            unavailable_clubs: Vec::new(),
        };

        let load = Task::perform(
            crate::api::get_leagues(builder.season),
            |result| match result {
                Ok(leagues) => Message::LeaguesLoaded(leagues),
                Err(err) => Message::DomainError(err.to_string()),
            },
        );

        (builder, load)
    }

    pub fn update(&mut self, msg: Message) -> Task<Message> {
        match msg {
            Message::TeamSlotSelected(slot) => self.selected_slot = slot,
            Message::PlayerSelected(idx) => {
                if let Some(slot) = self.selected_slot {
                    let player = self.players[idx].clone();
                    self.team[slot as usize] = Some(player.player);
                    self.selected_slot = None;
                    return Task::done(Message::TeamChanged);
                }
            }
            Message::DomainError(msg) => self.error = Some(msg),
            Message::TeamLoaded(players) => {
                for player in &mut self.team {
                    *player = None;
                }
                for player in players {
                    self.team[player.slot as usize - 1] = Some(player.player);
                }
                return Task::done(Message::TeamChanged);
            }
            Message::PlayersLoaded(players) => self.players = players,
            Message::LeaguesLoaded(leagues) => {
                self.leagues.clear();
                self.teams.clear();

                for league in leagues {
                    self.leagues.push(league.name.clone());
                    self.teams.insert(league.name, league.team);
                }

                if self.leagues.len() == 1 {
                    return Task::done(Message::LeagueSelected(self.leagues[0].clone()));
                }
            }
            Message::LeagueSelected(league) => {
                self.selected_league = Some(league.clone());
                let load_players = Task::perform(
                    crate::api::get_players(self.season, league.clone(), self.round),
                    |result| match result {
                        Ok(players) => Message::PlayersLoaded(players.unwrap_or_default()),
                        Err(error) => Message::DomainError(error.to_string()),
                    },
                );
                let load_team = Task::perform(
                    crate::api::get_team(self.season, league.clone(), self.round),
                    |result| match result {
                        Ok(players) => Message::TeamLoaded(players.unwrap_or_default()),
                        Err(error) => Message::DomainError(error.to_string()),
                    },
                );
                return Task::batch([load_players, load_team]);
            }
            Message::TeamChanged => {
                self.price = self.team.iter().fold(0, |acc, player| {
                    acc + player.as_ref().map(|player| player.price).unwrap_or(0)
                });

                let mut map: HashMap<&String, usize> = HashMap::new();
                for player in self.team[0..=14].iter().filter_map(Option::as_ref) {
                    if let Some(club) = &player.club {
                        *map.entry(club).or_default() += 1;
                    }
                }
                self.unavailable_clubs = map
                    .into_iter()
                    .filter_map(|(club, count)| if count >= 3 { Some(club.clone()) } else { None })
                    .collect();
            }
        }

        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        const WIDE_LAYOUT_MIN_WIDTH: f32 = 850.0;

        let content = responsive(|size| {
            if size.width >= WIDE_LAYOUT_MIN_WIDTH {
                row![self.view_team(), self.view_players()].spacing(16)
            } else if self.selected_slot.is_some() {
                row![self.view_players()]
            } else {
                row![self.view_team()]
            }
            .into()
        });

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(16)
            .into()
    }

    fn view_team(&self) -> Element<'_, Message> {
        let formation = column![
            formation_row([player_slot(&self.team, 11), player_slot(&self.team, 10)]),
            rule::horizontal(1),
            formation_row([player_slot(&self.team, 9), player_slot(&self.team, 8)]),
            formation_row([
                player_slot(&self.team, 7),
                player_slot(&self.team, 6),
                player_slot(&self.team, 5)
            ]),
            rule::horizontal(1),
            formation_row([
                player_slot(&self.team, 4),
                player_slot(&self.team, 3),
                player_slot(&self.team, 2)
            ]),
            formation_row([player_slot(&self.team, 1)]),
        ]
        .spacing(22)
        .align_x(Alignment::Center);

        let reserves = column![
            container(
                text("Reserves")
                    .size(20)
                    .align_x(Alignment::Center)
                    .width(Length::Fill)
            ),
            formation_row([
                player_slot(&self.team, 12),
                player_slot(&self.team, 13),
                player_slot(&self.team, 14),
            ]),
            formation_row([player_slot(&self.team, 15)])
        ]
        .spacing(8);

        container(
            column![
                row![
                    column![text("Your team").size(26), text("Formation 3-5-2").size(14),]
                        .spacing(2)
                        .width(Length::Fill),
                    self.squad_status(),
                ]
                .align_y(Alignment::Center),
                rule::horizontal(2),
                container(formation).width(Length::Fill).padding([24, 8]),
                rule::horizontal(1),
                reserves,
            ]
            .spacing(16),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(16)
        .into()
    }

    fn view_players(&self) -> Element<'_, Message> {
        let content = if let Some(error) = &self.error {
            container(text(error))
        } else {
            let pos: Option<Position> = self.selected_slot.map(|slot| slot_pos(slot));
            let remaining = 30_000_000 - self.price;

            let pos_filter = |player: &Player| pos.map_or(true, |pos| pos == player.position);
            let club_filter = |player: &Player| {
                player
                    .club
                    .as_ref()
                    .map(|club| !self.unavailable_clubs.contains(club))
                    .unwrap_or(false)
            };
            let price_filter = |player: &Player| player.price <= remaining;

            container(
                scrollable(column(
                    self.players
                        .iter()
                        .enumerate()
                        .filter(|(_, player)| pos_filter(&player.player))
                        .map(|(idx, player)| {
                            button(player_card(&player.player))
                                .on_press_maybe(
                                    (self.selected_slot.is_some()
                                        && club_filter(&player.player)
                                        && price_filter(&player.player)
                                        && player.manager.is_none()) // TODO
                                    .then_some(Message::PlayerSelected(idx)),
                                )
                                .into()
                        }),
                ))
                .width(Length::Fill),
            )
        };

        let header = column![
            text("Player selection").size(26),
            text(format!("{} players loaded", self.players.len()))
        ]
        .spacing(2)
        .width(Length::Fill);

        let header = if let Some(slot) = self.selected_slot {
            let pos = slot_pos(slot);
            let number = slot;

            row![
                header,
                button(
                    column![
                        text(pos.label()).size(20),
                        text(number)
                            .size(12)
                            .color(Color::from_rgba(1.0, 1.0, 1.0, 1.0))
                    ]
                    .spacing(1)
                    .align_x(Alignment::Center),
                )
                .on_press(Message::TeamSlotSelected(None))
            ]
        } else {
            row![header]
        };

        container(column![header, content].spacing(16))
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(16)
            .into()
    }

    fn squad_status(&self) -> Element<'_, Message> {
        container(
            row![
                column![
                    text!("{}", price(&self.price)).size(20),
                    text!("{} Budget", price(&30_000_000)).size(12)
                ]
                .spacing(1)
                .align_x(Alignment::Center),
                column![
                    text(format!(
                        "{}/15",
                        self.team.iter().filter_map(Option::as_ref).count()
                    ))
                    .size(20),
                    text("selected").size(12),
                ]
                .spacing(1)
                .align_x(Alignment::Center),
            ]
            .spacing(20),
        )
        .padding([6, 10])
        .style(container::rounded_box)
        .into()
    }
}

fn formation_row<'a>(
    slots: impl IntoIterator<Item = Element<'a, Message>>,
) -> Element<'a, Message> {
    container(row(slots).spacing(10).align_y(Alignment::Center))
        .width(Length::Fill)
        .center_x(Length::Fill)
        .into()
}

fn player_slot(team: &[Option<Player>], slot: u8) -> Element<'_, Message> {
    let player = team[slot as usize].as_ref();
    let pos = slot_pos(slot);
    let number = slot;

    let contents = match player {
        Some(player) => column![
            text(pos.label()).size(12),
            text(&player.last_name).size(16),
            text(&player.first_name).size(12),
        ]
        .spacing(3)
        .align_x(Alignment::Center),

        None => column![text(pos.label()).size(12), text("Empty").size(16)]
            .spacing(3)
            .align_x(Alignment::Center),
    }
    .width(Length::Fill);

    let watermark = text(number)
        .size(26)
        .color(Color::from_rgba(1.0, 1.0, 1.0, 0.40));

    let card = stack![bottom_right(watermark).padding(2), contents,]
        .width(Length::Fill)
        .height(Length::Fill);

    button(card)
        .on_press(Message::TeamSlotSelected(Some(slot)))
        .width(Length::Fixed(112.0))
        .height(Length::Fixed(82.0))
        .padding(8)
        .into()
}

fn player_card(player: &Player) -> Element<'_, Message> {
    let pos = player.position.label();
    let watermark = text(format!(
        "{} - {}",
        player.club.as_deref().unwrap_or("unavailable"),
        pos
    ))
    .size(12)
    .color(Color::from_rgba(1.0, 1.0, 1.0, 0.60));

    let content = container(row![
        container(row!(
            text(&player.last_name),
            text(", "),
            text(&player.first_name)
        ))
        .width(Length::Fill),
        container(text(price(&player.price))).width(Length::Fill),
    ])
    .width(Length::Fill);

    container(stack!(bottom_right(watermark).padding(2), content))
        .padding([0, 20])
        .into()
}

fn price(price: &usize) -> String {
    let mio = price / 1_000_000;
    let rmd = price % 1_000_000 / 100_000;

    format!("{}.{} Mio", mio, rmd)
}
