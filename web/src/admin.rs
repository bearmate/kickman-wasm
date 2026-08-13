use api::{
    auth::{Role, User},
    league::{League, LeagueUser},
};
use iced::{
    Element, Length, Task,
    widget::{
        Column, button, column, container, pick_list, row, rule, scrollable, space, stack, text,
        text_input,
    },
};

#[derive(Debug, Clone)]
pub enum Message {
    UsersLoaded(Vec<User>),
    LeaguesLoaded(Vec<League>),

    OpenAddUser,
    OpenAddLeague,
    OpenAddLeagueUser(String),

    CloseDialog,
    SubmitDialog,
    DialogNameChanged(String),
    DialogRoleChanged(Role),
    DialogSelectionChanged(String),
}

#[derive(Debug, Clone, Default)]
enum Dialog {
    #[default]
    None,
    AddUser,
    AddLeague,
    AddLeagueUser(String),
}

#[derive(Debug, Default)]
pub struct Admin {
    users: Vec<User>,
    leagues: Vec<League>,

    dialog: Dialog,
    dialog_name: String,
    dialog_role: Option<Role>,
    dialog_selection: Option<String>,
}

impl Admin {
    pub fn loader() -> Task<Message> {
        Task::none()
    }

    pub fn update(&mut self, msg: Message) {
        match msg {
            Message::UsersLoaded(users) => self.users = users,
            Message::LeaguesLoaded(leagues) => self.leagues = leagues,

            Message::OpenAddUser => self.dialog = Dialog::AddUser,
            Message::OpenAddLeague => self.dialog = Dialog::AddLeague,
            Message::OpenAddLeagueUser(league) => self.dialog = Dialog::AddLeagueUser(league),
            Message::CloseDialog => self.clear_dialog(),
            Message::SubmitDialog => todo!(),
            Message::DialogNameChanged(name) => self.dialog_name = name,
            Message::DialogRoleChanged(role) => self.dialog_role = Some(role),
            Message::DialogSelectionChanged(user) => self.dialog_selection = Some(user),
        }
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

    fn clear_dialog(&mut self) {
        self.dialog = Dialog::None;
        self.dialog_name = String::new();
        self.dialog_role = None;
        self.dialog_selection = None;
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
            button("Add").on_press(Message::OpenAddLeagueUser(league.name.clone())),
            // button("Remove").on_press(|_| todo!()),
        ]
        .spacing(8)
        .align_y(iced::Alignment::Center);

        let mut users = Column::new()
            .spacing(0)
            .push(header)
            .push(space().height(8))
            .push(rule::horizontal(1));

        if league.users.is_empty() {
            users = users.push(
                container(text("No users in this league"))
                    .padding([12, 8])
                    .width(Length::Fill),
            );
        } else {
            for user in &league.users {
                users = users
                    .push(self.league_user_row(&league.name, user))
                    .push(rule::horizontal(1));
            }
        }

        container(users).width(Length::Fill).padding([8, 0]).into()
    }

    fn league_user_row<'a>(&'a self, _league: &str, user: &'a LeagueUser) -> Element<'a, Message> {
        row![
            text(&user.name).size(16),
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
            Dialog::AddLeague => Some(
                column![
                    text("Add league").size(24),
                    text_input("League name", &self.dialog_name)
                        .on_input(Message::DialogNameChanged),
                    row![
                        button("Cancel").on_press(Message::CloseDialog),
                        button("Add").on_press(Message::SubmitDialog),
                    ]
                    .spacing(8),
                ]
                .spacing(16)
                .into(),
            ),
            Dialog::AddUser => Some(
                column![
                    text("Add user").size(24),
                    text_input("Username", &self.dialog_name).on_input(Message::DialogNameChanged),
                    pick_list(
                        [Role::Manager, Role::Admin],
                        self.dialog_role,
                        Message::DialogRoleChanged,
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
            Dialog::AddLeagueUser(_) => {
                let available_users = self
                    .users
                    .iter()
                    .map(|user| user.username.as_str())
                    .collect::<Vec<_>>();

                Some(
                    column![
                        text("Add user to league").size(24),
                        pick_list(available_users, self.dialog_selection.as_deref(), |user| {
                            Message::DialogSelectionChanged(user.to_string())
                        },)
                        .placeholder("Select user"),
                        pick_list(
                            [Role::Admin, Role::Manager],
                            self.dialog_role,
                            Message::DialogRoleChanged,
                        ),
                        row![
                            button("Cancel").on_press(Message::CloseDialog),
                            button("Add").on_press_maybe(
                                self.dialog_selection
                                    .as_ref()
                                    .map(|_| Message::SubmitDialog)
                            ),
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
