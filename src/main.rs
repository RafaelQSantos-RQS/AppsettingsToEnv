mod conversion;
mod icons;
mod theme;
mod ui;

use iced::{Size, window};
use theme::theme;
use ui::App;

fn main() -> iced::Result {
    iced::application(App::default, App::update, App::view)
        .title("Appsettings To Env")
        .window(window::Settings {
            size: Size::new(1280.0, 800.0),
            min_size: Some(Size::new(1280.0, 800.0)),
            max_size: Some(Size::new(1280.0, 800.0)),
            resizable: false,
            platform_specific: window::settings::PlatformSpecific {
                application_id: "appsettingstoenv".to_string(),
                ..Default::default()
            },
            ..Default::default()
        })
        .theme(|_: &App| theme())
        .run()
}
