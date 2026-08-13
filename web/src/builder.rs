use iced::{
    Alignment, Color, Element, Length, Task,
    widget::{
        bottom_right, button, column, container, responsive, row, rule, scrollable, stack, text,
    },
};

use crate::domain::{self, Player, Position, Team};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TeamSlot {
    Gk1,
    Def2,
    Def3,
    Def4,
    Mid5,
    Mid6,
    Mid7,
    Mid8,
    Mid9,
    Fwd10,
    Fwd11,
    GkR,
    DefR,
    MidR,
    FwdR,
}

impl TeamSlot {
    fn label(&self) -> (&'static str, &'static str) {
        use TeamSlot::*;
        match self {
            Gk1 => ("GK", "1"),
            GkR => ("GK", "R"),
            Def2 => ("DEF", "2"),
            Def3 => ("DEF", "3"),
            Def4 => ("DEF", "4"),
            DefR => ("DEF", "R"),
            Mid5 => ("MID", "5"),
            Mid6 => ("MID", "6"),
            Mid7 => ("MID", "7"),
            Mid8 => ("MID", "8"),
            Mid9 => ("MID", "9"),
            MidR => ("MID", "R"),
            Fwd10 => ("FWD", "10"),
            Fwd11 => ("FWD", "11"),
            FwdR => ("FWD", "R"),
        }
    }

    fn get(self, team: &Team) -> Option<&Player> {
        match self {
            TeamSlot::Gk1 => team.goalkeeper[0].as_ref(),
            TeamSlot::Def2 => team.defender[0].as_ref(),
            TeamSlot::Def3 => team.defender[1].as_ref(),
            TeamSlot::Def4 => team.defender[2].as_ref(),
            TeamSlot::Mid5 => team.midfielder[0].as_ref(),
            TeamSlot::Mid6 => team.midfielder[1].as_ref(),
            TeamSlot::Mid7 => team.midfielder[2].as_ref(),
            TeamSlot::Mid8 => team.midfielder[3].as_ref(),
            TeamSlot::Mid9 => team.midfielder[4].as_ref(),
            TeamSlot::Fwd10 => team.forward[0].as_ref(),
            TeamSlot::Fwd11 => team.forward[1].as_ref(),
            TeamSlot::GkR => team.reserve_goalkeeper.as_ref(),
            TeamSlot::DefR => team.reserve_defender.as_ref(),
            TeamSlot::MidR => team.reserve_midfielder.as_ref(),
            TeamSlot::FwdR => team.reserve_forward.as_ref(),
        }
    }

    fn get_mut(self, team: &mut Team) -> &mut Option<Player> {
        match self {
            TeamSlot::Gk1 => &mut team.goalkeeper[0],
            TeamSlot::Def2 => &mut team.defender[0],
            TeamSlot::Def3 => &mut team.defender[1],
            TeamSlot::Def4 => &mut team.defender[2],
            TeamSlot::Mid5 => &mut team.midfielder[0],
            TeamSlot::Mid6 => &mut team.midfielder[1],
            TeamSlot::Mid7 => &mut team.midfielder[2],
            TeamSlot::Mid8 => &mut team.midfielder[3],
            TeamSlot::Mid9 => &mut team.midfielder[4],
            TeamSlot::Fwd10 => &mut team.forward[0],
            TeamSlot::Fwd11 => &mut team.forward[1],
            TeamSlot::GkR => &mut team.reserve_goalkeeper,
            TeamSlot::DefR => &mut team.reserve_defender,
            TeamSlot::MidR => &mut team.reserve_midfielder,
            TeamSlot::FwdR => &mut team.reserve_forward,
        }
    }
}

impl Into<Position> for TeamSlot {
    fn into(self) -> Position {
        match self {
            TeamSlot::Gk1 | TeamSlot::GkR => Position::Goalkeeper,
            TeamSlot::Def2 | TeamSlot::Def3 | TeamSlot::Def4 | TeamSlot::DefR => Position::Defender,
            TeamSlot::Mid5
            | TeamSlot::Mid6
            | TeamSlot::Mid7
            | TeamSlot::Mid8
            | TeamSlot::Mid9
            | TeamSlot::MidR => Position::Midfielder,
            TeamSlot::Fwd10 | TeamSlot::Fwd11 | TeamSlot::FwdR => Position::Forward,
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) enum Message {
    // UI interaction
    TeamSlotSelected(Option<TeamSlot>),
    PlayerSelected(usize),

    // Domain info loading
    DomainError(String),
    TeamLoaded(Team),
    PlayersLoaded(Vec<Player>),
}

impl From<domain::Error> for Message {
    fn from(error: domain::Error) -> Self {
        Message::DomainError(error.to_string())
    }
}

#[derive(Debug, Default)]
pub struct Builder {
    // UI state
    selected_slot: Option<TeamSlot>,

    // Domain state
    error: Option<String>,
    team: Team,
    players: Vec<Player>,

    price: usize,
    unavailable_clubs: Vec<String>,
}

impl Builder {
    pub fn loader() -> Task<Message> {
        let team_loader = Task::perform(domain::load_team(), |result| match result {
            Ok(team) => Message::TeamLoaded(team),
            Err(err) => err.context("Failed to load team").into(),
        });
        let player_loader = Task::perform(domain::load_players(), |result| match result {
            Ok(players) => Message::PlayersLoaded(players),
            Err(err) => err.context("Failed to load player list").into(),
        });

        Task::batch([team_loader, player_loader])
    }

    pub fn update(&mut self, msg: Message) {
        match msg {
            Message::TeamSlotSelected(slot) => self.selected_slot = slot,
            Message::PlayerSelected(idx) => {
                if let Some(slot) = self.selected_slot {
                    let player = self.players[idx].clone();
                    assert!(player.position == slot.into());
                    *slot.get_mut(&mut self.team) = Some(player);
                    self.price = self.team.price();
                    self.unavailable_clubs = self.team.unavailable_clubs();
                }
                self.selected_slot = None;
            }
            Message::DomainError(msg) => self.error = Some(msg),
            Message::TeamLoaded(team) => self.team = team,
            Message::PlayersLoaded(players) => self.players = players,
        }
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
            formation_row([
                self.player_slot(TeamSlot::Fwd11),
                self.player_slot(TeamSlot::Fwd10)
            ]),
            rule::horizontal(1),
            formation_row([
                self.player_slot(TeamSlot::Mid9),
                self.player_slot(TeamSlot::Mid8)
            ]),
            formation_row([
                self.player_slot(TeamSlot::Mid7),
                self.player_slot(TeamSlot::Mid6),
                self.player_slot(TeamSlot::Mid5)
            ]),
            rule::horizontal(1),
            formation_row([
                self.player_slot(TeamSlot::Def4),
                self.player_slot(TeamSlot::Def3),
                self.player_slot(TeamSlot::Def2)
            ]),
            formation_row([self.player_slot(TeamSlot::Gk1)]),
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
                self.player_slot(TeamSlot::DefR),
                self.player_slot(TeamSlot::MidR),
                self.player_slot(TeamSlot::FwdR),
            ]),
            formation_row([self.player_slot(TeamSlot::GkR)])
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
            let pos: Option<Position> = self.selected_slot.map(|slot| slot.into());
            let remaining = 30_000_000 - self.price;

            let pos_filter = |player: &Player| pos.map_or(true, |pos| pos == player.position);
            let club_filter = |player: &Player| !self.unavailable_clubs.contains(&player.club);
            let price_filter = |player: &Player| player.price <= remaining;

            container(
                scrollable(column(
                    self.players
                        .iter()
                        .enumerate()
                        .filter(|(_, player)| pos_filter(player))
                        .map(|(idx, player)| {
                            button(player_card(player))
                                .on_press_maybe(
                                    (self.selected_slot.is_some()
                                        && club_filter(player)
                                        && price_filter(player))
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
            let (pos, number) = slot.label();

            row![
                header,
                button(
                    column![
                        text(pos).size(20),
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
                    text(format!("{}/15", self.team.count())).size(20),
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

    fn player_slot(&self, slot: TeamSlot) -> Element<'_, Message> {
        player_slot(&self.team, slot)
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

fn player_slot(team: &Team, slot: TeamSlot) -> Element<'_, Message> {
    let player = slot.get(team);
    let (pos, number) = slot.label();

    let contents = match player {
        Some(player) => column![
            text(pos).size(12),
            text(&player.last_name).size(16),
            text(&player.first_name).size(12),
        ]
        .spacing(3)
        .align_x(Alignment::Center),

        None => column![text(pos).size(12), text("Empty").size(16)]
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
    let pos = match player.position {
        domain::Position::Goalkeeper => "GK",
        domain::Position::Defender => "DEF",
        domain::Position::Midfielder => "MID",
        domain::Position::Forward => "FWD",
    };

    let watermark = text(format!("{} - {}", player.club, pos))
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
