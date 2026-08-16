mod admin;
mod api;
mod builder;

use ::api::{Role, User};
use iced::Length::{self, Fill};
use iced::widget::{Space, button, column, container, row, stack, text};
use iced::{Alignment, Color, Element, Task};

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
    ToggleMenu,
    OpenPage(Page),

    ErrorMessage(String),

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

#[derive(Debug)]
struct App {
    page: Page,
    menu_open: bool,
    is_admin: bool,

    admin: Admin,
    builder: Builder,

    error: Option<String>,
}

impl App {
    fn init() -> (Self, Task<Message>) {
        let (builder, load_builder) = Builder::init();
        let app = App {
            page: Page::default(),
            menu_open: false,
            is_admin: false,
            admin: Admin::init(),
            builder,
            error: None,
        };

        let load_session = Task::perform(api::get_user_session(), |result| match result {
            Ok(user) => Message::SessionLoaded(user),
            Err(error) => Message::ErrorMessage(error.to_string()),
        });
        let load_builder = load_builder.map(Message::BuilderMessage);

        (app, Task::batch([load_session, load_builder]))
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        log::info!("Message: {:?}", message);

        match message {
            // Main UI messages
            Message::ToggleMenu => self.menu_open = !self.menu_open,
            Message::OpenPage(page) => {
                self.page = page;
                self.menu_open = false
            }

            // Page UI messages
            Message::AdminMessage(msg) => return self.admin.update(msg).map(Message::AdminMessage),
            Message::BuilderMessage(msg) => {
                return self.builder.update(msg).map(Message::BuilderMessage);
            }

            // Session messages
            Message::SessionLoaded(user) => {
                let role = user.role;
                self.builder.set_user(user);

                if role == Role::Admin {
                    self.is_admin = true;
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
            Message::ErrorMessage(msg) => self.error = Some(msg),
        }

        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let top_bar = self.top_bar();

        let content = if let Some(error) = &self.error {
            container(text(error).color(Color::from_rgb8(255, 0, 0)))
        } else {
            container(match self.page {
                Page::Builder => self.builder.view().map(Message::BuilderMessage),
                Page::Admin => self.admin.view().map(Message::AdminMessage),
            })
        };

        let content_area: Element<'_, Message> = if self.menu_open {
            stack![
                content,
                container(self.menu_drawer())
                    .width(Fill)
                    .height(Fill)
                    .align_left(Fill),
            ]
            .width(Fill)
            .height(Fill)
            .into()
        } else {
            content.into()
        };

        column![top_bar, content_area,]
            .width(Fill)
            .height(Fill)
            .into()
    }

    fn top_bar(&self) -> Element<'_, Message> {
        container(
            row![
                button(menu_icon())
                    .on_press(Message::ToggleMenu)
                    .padding(12),
                text(self.page.name()).size(24).width(Length::Fill),
                button(text("Logout")).on_press(Message::Logout).padding(10),
            ]
            .spacing(16)
            .align_y(Alignment::Center),
        )
        .width(Fill)
        .into()
    }

    fn menu_drawer(&self) -> Element<'_, Message> {
        let menu_entry = |page: Page| {
            button(page.name())
                .on_press(Message::OpenPage(page))
                .width(Fill)
                .padding(16)
        };

        let column = column![text("Navigation").size(24), menu_entry(Page::Builder)].spacing(12);
        let column = if self.is_admin {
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
}

fn menu_icon<'a, Message: 'a>() -> Element<'a, Message> {
    let line = || {
        container(Space::new())
            .width(24)
            .height(3)
            .style(container::rounded_box)
    };

    column![line(), line(), line(),]
        .spacing(4)
        .align_x(Alignment::Center)
        .into()
}
