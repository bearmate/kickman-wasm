use api::{League, Role, Team, User};
use iced::{
    Element, Length, Task,
    widget::{
        Column, button, column, container, pick_list, row, rule, scrollable, space, stack, text,
        text_input,
    },
};
use web_sys::js_sys;

#[derive(Debug, Clone)]
pub enum Message {
    UsersLoaded(Vec<User>),
    LeaguesLoaded(Vec<League>),

    OpenAddUser,
    OpenAddLeague,
    OpenAddTeam(String),

    CloseDialog,
    SubmitDialog,
    DialogSubmitted,

    DialogTextInput1Changed(String),
    DialogTextInput2Changed(String),
    DialogTextInput3Changed(String),
    DialogTextPickerChanged(String),
    DialogRolePickerChanged(Role),

    DomainError(String),
}

#[derive(Debug, Clone)]
enum Dialog {
    None,
    AddUser {
        user: User,
        password: String,
    },
    AddLeague {
        league: String,
        season: usize,
    },
    AddTeam {
        team: Team,
        league: String,
        season: usize,
        available: Vec<String>,
    },
    Error {
        message: String,
    },
}

#[derive(Debug)]
pub struct Admin {
    users: Vec<User>,
    leagues: Vec<League>,

    dialog: Dialog,
}

impl Admin {
    pub fn season() -> usize {
        // TODO
        js_sys::Date::new_0().get_full_year() as usize
    }

    pub fn init() -> Self {
        Admin {
            users: Vec::new(),
            leagues: Vec::new(),
            dialog: Dialog::None,
        }
    }

    pub fn loader() -> Task<Message> {
        let season = Self::season();

        let load_users = Task::perform(crate::api::get_users(), |result| match result {
            Ok(users) => Message::UsersLoaded(users),
            Err(err) => Message::DomainError(err.to_string()),
        });
        let load_leagues = Task::perform(crate::api::get_leagues(season), |result| match result {
            Ok(leagues) => Message::LeaguesLoaded(leagues),
            Err(err) => Message::DomainError(err.to_string()),
        });

        Task::batch([load_users, load_leagues])
    }

    pub fn update(&mut self, msg: Message) -> Task<Message> {
        match msg {
            Message::UsersLoaded(users) => self.users = users,
            Message::LeaguesLoaded(leagues) => self.leagues = leagues,

            Message::OpenAddUser => {
                self.dialog = Dialog::AddUser {
                    user: User {
                        username: String::new(),
                        display_name: String::new(),
                        role: Role::Manager,
                    },
                    password: String::new(),
                }
            }
            Message::OpenAddLeague => {
                self.dialog = Dialog::AddLeague {
                    league: String::new(),
                    season: Self::season(),
                }
            }
            Message::OpenAddTeam(league) => {
                let selected_league = self
                    .leagues
                    .iter()
                    .find(|l| l.name == league)
                    .expect("League was selected and should exist");

                let league_users: Vec<_> = selected_league
                    .teams
                    .iter()
                    .map(|t| t.username.clone())
                    .collect();

                let available = self
                    .users
                    .iter()
                    .map(|user| &user.username)
                    .filter(|user| !league_users.contains(user))
                    .cloned()
                    .collect();

                self.dialog = Dialog::AddTeam {
                    league,
                    season: Self::season(),
                    team: Team {
                        name: String::new(),
                        username: String::new(),
                    },
                    available,
                }
            }
            Message::CloseDialog => self.dialog.clear(),
            Message::SubmitDialog => return self.dialog.submit(),
            Message::DomainError(error) => self.dialog = Dialog::Error { message: error },
            Message::DialogSubmitted => return Self::loader(),

            Message::DialogTextInput1Changed(s) => match &mut self.dialog {
                Dialog::AddLeague { league, .. } => *league = s,
                Dialog::AddUser { user, .. } => user.username = s,
                Dialog::AddTeam { team, .. } => team.name = s,
                _ => (),
            },
            Message::DialogTextInput2Changed(s) => match &mut self.dialog {
                Dialog::AddUser { user, .. } => user.display_name = s,
                _ => (),
            },
            Message::DialogTextInput3Changed(s) => match &mut self.dialog {
                Dialog::AddUser { password, .. } => *password = s,
                _ => (),
            },
            Message::DialogTextPickerChanged(s) => match &mut self.dialog {
                Dialog::AddTeam { team, .. } => team.username = s,
                _ => (),
            },
            Message::DialogRolePickerChanged(role) => match &mut self.dialog {
                Dialog::AddUser { user, .. } => user.role = role,
                _ => (),
            },
        }

        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        let content = column![self.users_view(), space().height(40), self.leagues_view(),]
            .width(Length::Fill)
            .max_width(900)
            .padding(24);

        let content = container(scrollable(content))
            .width(Length::Fill)
            .center_x(Length::Fill);

        if let Some(dialog) = self.dialog() {
            let overlay = container(
                container(dialog)
                    .width(Length::Fixed(420.0))
                    .padding(24)
                    .style(container::rounded_box),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill);
            stack![content, overlay].into()
        } else {
            content.into()
        }
    }

    fn users_view(&self) -> Element<'_, Message> {
        let header = row![
            text("Users").size(24),
            space().width(Length::Fill),
            button("Add").on_press(Message::OpenAddUser),
        ]
        .align_y(iced::Alignment::Center);

        let mut users = Column::new()
            .spacing(0)
            .push(header)
            .push(space().height(12))
            .push(rule::horizontal(1));

        if self.users.is_empty() {
            users = users.push(
                container(text("No users"))
                    .padding([16, 8])
                    .width(Length::Fill),
            );
        } else {
            for user in &self.users {
                users = users.push(self.user_row(user)).push(rule::horizontal(1));
            }
        }

        users.into()
    }

    fn user_row<'a>(&'a self, user: &'a User) -> Element<'a, Message> {
        row![
            column![
                text(&user.username).size(16),
                text(user.role.to_string()).size(12),
            ]
            .spacing(3),
            space().width(Length::Fill),
            //button("Remove").on_press(|_| todo!()),
        ]
        .align_y(iced::Alignment::Center)
        .padding([12, 8])
        .into()
    }

    fn leagues_view(&self) -> Element<'_, Message> {
        let header = row![
            text("Leagues").size(24),
            space().width(Length::Fill),
            button("Add").on_press(Message::OpenAddLeague),
        ]
        .align_y(iced::Alignment::Center);

        let mut leagues = Column::new().spacing(24).push(header);

        if self.leagues.is_empty() {
            leagues = leagues.push(
                container(text("No leagues"))
                    .padding([16, 8])
                    .width(Length::Fill),
            );
        } else {
            for league in &self.leagues {
                leagues = leagues.push(self.league_view(league));
            }
        }

        leagues.into()
    }

    fn league_view<'a>(&'a self, league: &'a League) -> Element<'a, Message> {
        let header = row![
            text(&league.name).size(20),
            space().width(Length::Fill),
            button("Add").on_press(Message::OpenAddTeam(league.name.clone())),
            // button("Remove").on_press(|_| todo!()),
        ]
        .spacing(8)
        .align_y(iced::Alignment::Center);

        let mut users = Column::new()
            .spacing(0)
            .push(header)
            .push(space().height(8))
            .push(rule::horizontal(1));

        if league.teams.is_empty() {
            users = users.push(
                container(text("No users in this league"))
                    .padding([12, 8])
                    .width(Length::Fill),
            );
        } else {
            for team in &league.teams {
                users = users
                    .push(self.league_user_row(&league.name, &team.username))
                    .push(rule::horizontal(1));
            }
        }

        container(users).width(Length::Fill).padding([8, 0]).into()
    }

    fn league_user_row<'a>(&'a self, _league: &str, user: &'a String) -> Element<'a, Message> {
        row![
            text(user).size(16),
            space().width(Length::Fill),
            // button("Remove").on_press(|_| todo!()),
        ]
        .align_y(iced::Alignment::Center)
        .padding([10, 8])
        .into()
    }

    fn dialog(&self) -> Option<Element<'_, Message>> {
        match &self.dialog {
            Dialog::None => None,
            Dialog::Error { message } => Some(
                column![
                    text(format!("Error: {message}")),
                    button("OK").on_press(Message::CloseDialog),
                ]
                .spacing(16)
                .into(),
            ),
            Dialog::AddLeague { league, .. } => Some(
                column![
                    text("Add league").size(24),
                    text_input("League name", league).on_input(Message::DialogTextInput1Changed),
                    row![
                        button("Cancel").on_press(Message::CloseDialog),
                        button("Add").on_press(Message::SubmitDialog),
                    ]
                    .spacing(8),
                ]
                .spacing(16)
                .into(),
            ),
            Dialog::AddUser { user, password } => Some(
                column![
                    text("Add user").size(24),
                    text_input("Username", &user.username)
                        .on_input(Message::DialogTextInput1Changed),
                    text_input("Display Name", &user.display_name)
                        .on_input(Message::DialogTextInput2Changed),
                    text_input("Password", password).on_input(Message::DialogTextInput3Changed),
                    pick_list(
                        [Role::Manager, Role::Admin],
                        Some(user.role),
                        Message::DialogRolePickerChanged,
                    ),
                    row![
                        button("Cancel").on_press(Message::CloseDialog),
                        button("Add").on_press(Message::SubmitDialog),
                    ]
                    .spacing(8),
                ]
                .spacing(16)
                .into(),
            ),
            Dialog::AddTeam {
                team,
                league,
                available,
                ..
            } => {
                let selected = if team.username.is_empty() {
                    None
                } else {
                    Some(&team.username)
                };

                Some(
                    column![
                        text(format!("Add team to league: {}", league)).size(24),
                        pick_list(available.as_slice(), selected, |u| {
                            Message::DialogTextPickerChanged(u.to_string())
                        })
                        .placeholder("Select user"),
                        text_input("Team Name", &team.name)
                            .on_input(Message::DialogTextInput1Changed),
                        row![
                            button("Cancel").on_press(Message::CloseDialog),
                            button("Add")
                                .on_press_maybe(selected.is_some().then(|| Message::SubmitDialog)),
                        ]
                        .spacing(8),
                    ]
                    .spacing(16)
                    .into(),
                )
            }
        }
    }
}

impl Dialog {
    fn submit(&mut self) -> Task<Message> {
        match std::mem::replace(self, Dialog::None) {
            Dialog::None => Task::none(),
            Dialog::Error { .. } => Task::none(),
            Dialog::AddUser { user, password } => Task::perform(
                crate::api::add_user(user, password.clone()),
                |result| match result {
                    Ok(_) => Message::DialogSubmitted,
                    Err(err) => Message::DomainError(err.to_string()),
                },
            ),
            Dialog::AddLeague { league, season } => Task::perform(
                crate::api::add_league(league, season),
                |result| match result {
                    Ok(_) => Message::DialogSubmitted,
                    Err(err) => Message::DomainError(err.to_string()),
                },
            ),
            Dialog::AddTeam {
                team,
                league,
                season,
                ..
            } => Task::perform(
                crate::api::add_team(team, league, season),
                |result| match result {
                    Ok(_) => Message::DialogSubmitted,
                    Err(err) => Message::DomainError(err.to_string()),
                },
            ),
        }
    }

    fn clear(&mut self) {
        *self = Dialog::None;
    }
}
