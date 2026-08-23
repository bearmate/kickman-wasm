mod admin;
mod api;
mod builder;

use ::api::{Role, User};
use iced::Length::{self, Fill};
use iced::widget::{Space, button, column, container, row, rule, stack, text, text_input};
use iced::{Alignment, Element, Task};

use crate::admin::Admin;
use crate::builder::Builder;

fn main() -> iced::Result {
    #[cfg(target_arch = "wasm32")]
    {
        console_log::init().expect("failed to initialize browser logger");
        std::panic::set_hook(Box::new(console_error_panic_hook::hook));
    }

    iced::application(App::init, App::update, App::view)
        .title("KickMan")
        .theme(iced::Theme::Dracula)
        .run()
}

#[derive(Debug, Clone)]
enum Message {
    ToggleMenu(Menu),
    OpenPage(Page),

    ProfileChanged,
    DisplayNameChanged(String),
    SaveDisplayName,
    CurrentPasswordChanged(String),
    NewPasswordChanged(String),
    ConfirmPasswordChanged(String),
    ChangePassword,

    Message(String),
    ErrorMessage(String),
    MessageConfirmed,

    AdminMessage(admin::Message),
    BuilderMessage(builder::Message),

    SessionLoaded(User),

    Logout,
    LoggedOut,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum Page {
    #[default]
    Builder,
    Admin,
}

impl Page {
    fn name(&self) -> &'static str {
        match self {
            Page::Builder => "Team Builder",
            Page::Admin => "Admin",
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum Menu {
    #[default]
    None,
    Navigation,
    Profile,
}

#[derive(Debug)]
struct App {
    page: Page,
    menu: Menu,

    user: Option<User>,
    display_name_change: String,
    password_change: (String, String, String),

    admin: Admin,
    builder: Builder,

    message: Option<String>,
}

impl App {
    fn load_sesion() -> Task<Message> {
        Task::perform(api::get_user_session(), |result| match result {
            Ok(user) => Message::SessionLoaded(user),
            Err(error) => Message::ErrorMessage(error.to_string()),
        })
    }

    fn init() -> (Self, Task<Message>) {
        let (builder, load_builder) = Builder::init();
        let app = App {
            page: Page::default(),
            menu: Menu::default(),
            user: None,
            display_name_change: String::new(),
            password_change: (String::new(), String::new(), String::new()),
            admin: Admin::init(),
            builder,
            message: None,
        };

        let load_session = Self::load_sesion();
        let load_builder = load_builder.map(Message::BuilderMessage);

        (app, Task::batch([load_session, load_builder]))
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            // Navigation UI messages
            Message::ToggleMenu(menu) => {
                if self.menu == menu {
                    self.menu = Menu::None
                } else {
                    self.menu = menu
                }
            }
            Message::OpenPage(page) => {
                self.page = page;
                self.menu = Menu::None;
            }

            // Profile UI messages
            Message::DisplayNameChanged(s) => self.display_name_change = s,
            Message::SaveDisplayName => {
                return Task::perform(
                    api::update_user_display_name(self.display_name_change.clone()),
                    |result| match result {
                        Ok(_) => Message::ProfileChanged,
                        Err(err) => Message::ErrorMessage(err.to_string()),
                    },
                );
            }
            Message::ProfileChanged => return Self::load_sesion(),
            Message::CurrentPasswordChanged(s) => self.password_change.0 = s,
            Message::NewPasswordChanged(s) => self.password_change.1 = s,
            Message::ConfirmPasswordChanged(s) => self.password_change.2 = s,
            Message::ChangePassword => {
                let current_password = self.password_change.0.clone();
                let new_password = self.password_change.1.clone();

                self.password_change.0.clear();
                self.password_change.1.clear();
                self.password_change.2.clear();

                return Task::perform(
                    api::update_user_password(current_password, new_password),
                    |result| match result {
                        Ok(_) => Message::Message("Password successfully changed".to_string()),
                        Err(err) => Message::ErrorMessage(err.to_string()),
                    },
                );
            }

            // Page UI messages
            Message::AdminMessage(msg) => return self.admin.update(msg).map(Message::AdminMessage),
            Message::BuilderMessage(msg) => {
                return self.builder.update(msg).map(Message::BuilderMessage);
            }

            // Session messages
            Message::SessionLoaded(user) => {
                let is_admin = user.role == Role::Admin;

                self.builder.set_user(user.clone());
                self.display_name_change = user.display_name.clone();
                self.user = Some(user);

                if is_admin {
                    return Admin::loader().map(Message::AdminMessage);
                }
            }
            Message::Logout => {
                return Task::perform(api::logout_user(), |_| Message::LoggedOut);
            }
            Message::LoggedOut => {
                if let Err(err) = web_sys::window()
                    .unwrap()
                    .location()
                    .set_href(::api::auth::endpoints::LOGIN)
                {
                    return Task::done(Message::ErrorMessage(format!("{:?}", err)));
                }
            }

            // Error messages
            Message::Message(msg) => self.message = Some(msg),
            Message::ErrorMessage(msg) => self.message = Some(format!("Error: {msg}")),
            Message::MessageConfirmed => self.message = None,
        }

        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let top_bar = self.top_bar();

        let content = container(match self.page {
            Page::Builder => self.builder.view().map(Message::BuilderMessage),
            Page::Admin => self.admin.view().map(Message::AdminMessage),
        });

        let content: Element<'_, Message> = match self.menu {
            Menu::None => content.into(),
            Menu::Navigation => stack![
                content,
                container(self.navigation_drawer())
                    .width(Fill)
                    .height(Fill)
                    .align_left(Fill),
            ]
            .width(Fill)
            .height(Fill)
            .into(),
            Menu::Profile => stack![
                content,
                container(self.profile_drawer())
                    .width(Fill)
                    .height(Fill)
                    .align_right(Fill),
            ]
            .width(Fill)
            .height(Fill)
            .into(),
        };

        let content: Element<'_, Message> = if let Some(msg) = self.message.as_deref() {
            let overlay = container(
                container(column![
                    text(msg),
                    button("OK").on_press(Message::MessageConfirmed)
                ])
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
        };

        column![top_bar, content].width(Fill).height(Fill).into()
    }

    fn top_bar(&self) -> Element<'_, Message> {
        container(
            row![
                button(menu_icon())
                    .on_press(Message::ToggleMenu(Menu::Navigation))
                    .padding(10),
                text(self.page.name()).size(24).width(Length::Fill),
                button(profile_icon())
                    .on_press(Message::ToggleMenu(Menu::Profile))
                    .padding(10),
            ]
            .spacing(16)
            .align_y(Alignment::Center),
        )
        .width(Fill)
        .into()
    }

    fn navigation_drawer(&self) -> Element<'_, Message> {
        let menu_entry = |page: Page| {
            button(page.name())
                .on_press(Message::OpenPage(page))
                .width(Fill)
                .padding(16)
        };

        let column = column![text("Navigation").size(24), menu_entry(Page::Builder)].spacing(12);
        let column = if self
            .user
            .as_ref()
            .map_or(false, |user| user.role == Role::Admin)
        {
            column.extend([menu_entry(Page::Admin).into()])
        } else {
            column
        };

        container(column)
            .width(280)
            .height(Fill)
            .padding(16)
            .style(container::rounded_box)
            .into()
    }

    fn profile_drawer(&self) -> Element<'_, Message> {
        let username = self
            .user
            .as_ref()
            .map_or("???", |user| user.username.as_str());
        let display_name = self
            .user
            .as_ref()
            .map_or("???", |user| user.display_name.as_str());

        container(
            column![
                column![text("Username").size(14), text(username).size(18),].spacing(4),
                column![
                    text("Display name").size(14),
                    text_input("Display name", &self.display_name_change)
                        .on_input(Message::DisplayNameChanged),
                    button("Save display name").on_press_maybe(
                        (display_name != self.display_name_change)
                            .then_some(Message::SaveDisplayName)
                    ),
                ]
                .spacing(8),
                rule::horizontal(3),
                column![
                    text("Change password").size(18),
                    text_input("Current password", &self.password_change.0)
                        .secure(true)
                        .on_input(Message::CurrentPasswordChanged),
                    text_input("New password", &self.password_change.1)
                        .secure(true)
                        .on_input(Message::NewPasswordChanged),
                    text_input("Confirm new password", &self.password_change.2)
                        .secure(true)
                        .on_input(Message::ConfirmPasswordChanged),
                    button("Change password").on_press_maybe(
                        (!self.password_change.0.is_empty()
                            && !self.password_change.1.is_empty()
                            && self.password_change.1 == self.password_change.2)
                            .then_some(Message::ChangePassword)
                    ),
                ]
                .spacing(8),
                rule::horizontal(3),
                container(
                    button(text("Logout").align_x(Alignment::Center).width(Fill))
                        .on_press(Message::Logout)
                        .width(Length::Fill)
                )
                .width(Length::Fill),
            ]
            .spacing(20)
            .padding(20)
            .width(Length::Fill),
        )
        .width(280)
        .height(Fill)
        .padding(16)
        .style(container::rounded_box)
        .into()
    }
}

fn menu_icon<'a, Message: 'a>() -> Element<'a, Message> {
    let line = || {
        container(Space::new())
            .width(24)
            .height(3)
            .style(container::rounded_box)
    };

    container(
        column![line(), line(), line()]
            .spacing(4)
            .align_x(Alignment::Center),
    )
    .width(32)
    .height(32)
    .align_x(iced::alignment::Horizontal::Center)
    .align_y(iced::alignment::Vertical::Center)
    .into()
}

fn profile_icon<'a, Message: 'a>() -> Element<'a, Message> {
    let part = |width, height, radius: f32| {
        container(Space::new())
            .width(width)
            .height(height)
            .style(move |theme| {
                let mut style = container::rounded_box(theme);
                style.border.radius = radius.into();
                style
            })
    };

    container(
        column![part(12, 12, 6.0), part(24, 12, 6.0),]
            .spacing(3)
            .align_x(Alignment::Center),
    )
    .width(32)
    .height(32)
    .align_x(iced::alignment::Horizontal::Center)
    .align_y(iced::alignment::Vertical::Center)
    .into()
}
