use iced::{
    Alignment, Element,
    Length::{self, Fill},
    widget::{button, column, container, row, rule, text},
};

use crate::domain::{Player, Team};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TeamSlot {
    Goalkeeper(usize),
    Defender(usize),
    Midfielder(usize),
    Forward(usize),

    ReserveGoalkeeper,
    ReserveDefender,
    ReserveMidfielder,
    ReserveForward,
}

#[derive(Debug, Clone)]
pub enum Message {
    TeamSlotPressed(TeamSlot),
}

#[derive(Debug, Default)]
pub struct TeamPane {
    team: Team,
}

impl TeamPane {
    pub fn update(&mut self, msg: Message) {
        match msg {
            Message::TeamSlotPressed(_) => {}
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let formation =
            column![
                formation_row(self.team.forward.iter().enumerate().map(|(index, player)| {
                    player_slot(player.as_ref(), "FWD", TeamSlot::Forward(index))
                }),),
                rule::horizontal(1),
                formation_row(self.team.midfielder[..2].iter().enumerate().map(
                    |(index, player)| {
                        player_slot(player.as_ref(), "MID", TeamSlot::Midfielder(index))
                    }
                ),),
                formation_row(self.team.midfielder[2..].iter().enumerate().map(
                    |(index, player)| {
                        player_slot(player.as_ref(), "MID", TeamSlot::Midfielder(index))
                    }
                ),),
                rule::horizontal(1),
                formation_row(
                    self.team
                        .defender
                        .iter()
                        .enumerate()
                        .map(|(index, player)| {
                            player_slot(player.as_ref(), "DEF", TeamSlot::Defender(index))
                        }),
                ),
                formation_row(
                    self.team
                        .goalkeeper
                        .iter()
                        .enumerate()
                        .map(|(index, player)| {
                            player_slot(player.as_ref(), "GK", TeamSlot::Goalkeeper(index))
                        }),
                ),
            ]
            .spacing(22)
            .align_x(Alignment::Center);

        let reserves = column![
            text("Reserves").size(20),
            reserve_row(
                "GK",
                self.team.reserve_goalkeeper.as_ref(),
                TeamSlot::ReserveGoalkeeper,
            ),
            reserve_row(
                "DEF",
                self.team.reserve_defender.as_ref(),
                TeamSlot::ReserveDefender,
            ),
            reserve_row(
                "MID",
                self.team.reserve_midfielder.as_ref(),
                TeamSlot::ReserveMidfielder,
            ),
            reserve_row(
                "FWD",
                self.team.reserve_forward.as_ref(),
                TeamSlot::ReserveForward,
            ),
        ]
        .spacing(8);

        container(
            column![
                row![
                    column![text("Your team").size(26), text("Formation 3-5-2").size(14),]
                        .spacing(2)
                        .width(Fill),
                    self.squad_count(),
                ]
                .align_y(Alignment::Center),
                rule::horizontal(2),
                container(formation).width(Fill).padding([24, 8]),
                rule::horizontal(1),
                reserves,
            ]
            .spacing(16),
        )
        .width(Fill)
        .height(Fill)
        .padding(16)
        .into()
    }

    fn squad_count(&self) -> Element<'_, Message> {
        let starters = self
            .team
            .goalkeeper
            .iter()
            .chain(self.team.defender.iter())
            .chain(self.team.midfielder.iter())
            .chain(self.team.forward.iter())
            .filter(|player| player.is_some())
            .count();

        let reserves = [
            self.team.reserve_goalkeeper.as_ref(),
            self.team.reserve_defender.as_ref(),
            self.team.reserve_midfielder.as_ref(),
            self.team.reserve_forward.as_ref(),
        ]
        .into_iter()
        .filter(Option::is_some)
        .count();

        let selected = starters + reserves;

        container(
            column![
                text(format!("{selected}/15")).size(20),
                text("selected").size(12),
            ]
            .spacing(1)
            .align_x(Alignment::Center),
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
        .width(Fill)
        .center_x(Fill)
        .into()
}

fn player_slot<'a>(
    player: Option<&'a Player>,
    position_label: &'static str,
    slot: TeamSlot,
) -> Element<'a, Message> {
    let contents = match player {
        Some(player) => column![
            text(position_label).size(12),
            text(&player.last_name).size(16),
            text(&player.first_name).size(12),
        ]
        .spacing(3)
        .align_x(Alignment::Center),

        None => column![text(position_label).size(12), text("Empty").size(16)]
            .spacing(3)
            .align_x(Alignment::Center),
    }
    .width(Fill);

    button(contents)
        .on_press(Message::TeamSlotPressed(slot))
        .width(Length::Fixed(112.0))
        .height(Length::Fixed(82.0))
        .padding(8)
        .into()
}

fn reserve_row<'a>(
    position: &'static str,
    player: Option<&'a Player>,
    slot: TeamSlot,
) -> Element<'a, Message> {
    let player_name = match player {
        Some(player) => {
            format!("{} {}", player.first_name, player.last_name)
        }
        None => String::from("Empty"),
    };

    button(
        row![
            column![text(position).size(12), text(player_name).size(16),]
                .spacing(3)
                .width(Fill)
        ]
        .align_y(Alignment::Center),
    )
    .on_press(Message::TeamSlotPressed(slot))
    .width(Fill)
    .padding([12, 14])
    .into()
}
