use iced::widget::{button, container, text, text_editor};
use iced::{Background, Border, Color, Theme};

// Linear dark palette, measured from linear.app (see openspec/changes/linear-palette)
pub(crate) const CANVAS: Color = Color::from_rgb8(0x08, 0x09, 0x0A);
pub(crate) const SURFACE: Color = Color::from_rgb8(0x16, 0x17, 0x18);
pub(crate) const TEXT: Color = Color::from_rgb8(0xF7, 0xF8, 0xF8);
const MUTED: Color = Color::from_rgb8(0x8A, 0x8F, 0x98);
const FROST: Color = Color::from_rgb8(0xD0, 0xD6, 0xE0);
const HOVER: Color = Color::from_rgb8(0x28, 0x28, 0x2C);
// Linear hairlines are 1.2-1.8:1; brighten to keep the app's 3:1 rule
const BORDER: Color = Color::from_rgb8(0x63, 0x65, 0x6B);
const CTA: Color = Color::from_rgb8(0xE5, 0xE5, 0xE6);
const CTA_PRESSED: Color = Color::from_rgb8(0xCF, 0xCF, 0xD1);
pub(crate) const SUCCESS: Color = Color::from_rgb8(0x4C, 0xB7, 0x82);
const WARNING: Color = Color::from_rgb8(0xF2, 0xC9, 0x4C);
pub(crate) const DANGER: Color = Color::from_rgb8(0xEB, 0x57, 0x57);

// Component
pub(crate) const SPACE_XS: f32 = 4.0;
pub(crate) const SPACE_SM: f32 = 8.0;
pub(crate) const SPACE_MD: f32 = 12.0;
pub(crate) const SPACE_LG: f32 = 16.0;
const RADIUS_SM: f32 = 6.0;
const RADIUS_MD: f32 = 8.0;
pub(crate) const BUTTON_SIZE: f32 = 36.0;
pub(crate) const FONT_SMALL: f32 = 13.0;
pub(crate) const FONT_MONO: f32 = 14.0;

pub(crate) fn muted() -> Color {
    MUTED
}

pub(crate) fn border_color() -> Color {
    BORDER
}

pub(crate) fn theme() -> Theme {
    Theme::custom(
        "Linear",
        iced::theme::Palette {
            background: CANVAS,
            text: TEXT,
            primary: CTA,
            success: SUCCESS,
            warning: WARNING,
            danger: DANGER,
        },
    )
}

pub(crate) fn root_style() -> impl Fn(&Theme) -> container::Style {
    move |_theme| container::Style {
        background: Some(Background::Color(CANVAS)),
        ..Default::default()
    }
}

pub(crate) fn pane_style() -> impl Fn(&Theme) -> container::Style {
    move |_theme| container::Style {
        background: Some(Background::Color(SURFACE)),
        border: Border {
            color: border_color(),
            width: 1.0,
            radius: RADIUS_MD.into(),
        },
        ..Default::default()
    }
}

pub(crate) fn action_button_style(
    primary: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| button::Style {
        background: Some(Background::Color(if primary {
            match status {
                button::Status::Pressed => CTA_PRESSED,
                _ => CTA,
            }
        } else {
            match status {
                button::Status::Hovered | button::Status::Pressed => HOVER,
                _ => SURFACE,
            }
        })),
        text_color: if primary { CANVAS } else { TEXT },
        border: Border {
            color: if primary { CTA } else { border_color() },
            width: if primary { 0.0 } else { 1.0 },
            radius: RADIUS_SM.into(),
        },
        ..Default::default()
    }
}

pub(crate) fn editor_style() -> impl Fn(&Theme, text_editor::Status) -> text_editor::Style {
    move |_theme, _status| text_editor::Style {
        background: Background::Color(Color::TRANSPARENT),
        border: Border::default(),
        placeholder: muted(),
        value: TEXT,
        selection: Color { a: 0.25, ..FROST },
    }
}

pub(crate) fn muted_text() -> impl Fn(&Theme) -> text::Style {
    move |_theme| text::Style {
        color: Some(muted()),
    }
}

pub(crate) fn danger_text() -> impl Fn(&Theme) -> text::Style {
    move |_theme| text::Style {
        color: Some(DANGER),
    }
}
