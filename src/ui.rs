use crate::conversion::{Conversion, Direction, normalize_file};
use crate::icons::{
    ICON_COPY, ICON_GITHUB, ICON_INFO, ICON_LINKEDIN, ICON_SAVE, ICON_TRASH, ICON_UPLOAD, ICON_X,
};
use crate::theme::{
    BUTTON_SIZE, CANVAS, DANGER, FONT_MONO, FONT_SMALL, SPACE_LG, SPACE_MD, SPACE_SM, SPACE_XS,
    SUCCESS, TEXT, action_button_style, border_color, danger_text, editor_style, muted, muted_text,
    pane_style, root_style,
};
use iced::widget::{
    button, center, column, container, mouse_area, opaque, row, scrollable, space, stack, svg,
    text, text_editor,
};
use iced::{Alignment, Background, Border, Color, Element, Fill, Font, Task};

#[derive(Clone, Copy, Debug)]
enum StatusKind {
    Success,
    Error,
    Info,
}

#[derive(Clone, Debug)]
pub(crate) struct Status {
    kind: StatusKind,
    text: String,
}

impl Status {
    fn success(text: impl Into<String>) -> Self {
        Self {
            kind: StatusKind::Success,
            text: text.into(),
        }
    }

    fn error(text: impl Into<String>) -> Self {
        Self {
            kind: StatusKind::Error,
            text: text.into(),
        }
    }

    fn info(text: impl Into<String>) -> Self {
        Self {
            kind: StatusKind::Info,
            text: text.into(),
        }
    }
}

#[derive(Default)]
pub(crate) struct App {
    input: text_editor::Content,
    direction: Direction,
    conversion: Conversion,
    status: Option<Status>,
    about_open: bool,
}

#[derive(Debug, Clone)]
pub(crate) enum Message {
    InputEdited(text_editor::Action),
    UploadRequested,
    UploadFinished(Option<Result<String, String>>),
    SaveRequested,
    SaveFinished(Option<Status>),
    ClearRequested,
    CopyRequested,
    AboutOpened,
    AboutClosed,
    OpenGithub,
    OpenLinkedin,
}

impl App {
    fn set_input(&mut self, text: &str) {
        self.input = text_editor::Content::with_text(text);
        self.recalculate();
    }

    fn recalculate(&mut self) {
        let text = self.input.text();
        self.direction = Direction::detect(&text);
        self.conversion = Conversion::from_input(&text);
        self.status = None;
    }

    pub(crate) fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::InputEdited(action) => {
                self.input.perform(action);
                self.recalculate();
            }
            Message::UploadRequested => {
                return Task::perform(
                    pick_file("JSON / ENV", FILE_EXTENSIONS),
                    Message::UploadFinished,
                );
            }
            Message::UploadFinished(Some(Ok(content))) => {
                self.set_input(normalize_file(&content));
            }
            Message::UploadFinished(Some(Err(error))) => {
                self.set_input("");
                self.status = Some(Status::error(format!("Failed to read file: {error}")));
            }
            Message::UploadFinished(None) => {} // user cancelled
            Message::SaveRequested => {
                let Some(output) = self.conversion.output().filter(|o| !o.is_empty()) else {
                    self.status = Some(Status::info("Nothing to save"));
                    return Task::none();
                };
                let (filter, extension, filename) = match self.direction {
                    Direction::JsonToEnv => ("ENV", "env", "appsettings.env"),
                    Direction::EnvToJson => ("JSON", "json", "appsettings.json"),
                };
                return Task::perform(
                    save_file(output.to_string(), filter, extension, filename),
                    Message::SaveFinished,
                );
            }
            Message::SaveFinished(Some(status)) => self.status = Some(status),
            Message::SaveFinished(None) => {} // user cancelled
            Message::ClearRequested => self.set_input(""),
            Message::CopyRequested => {
                let Some(output) = self.conversion.output().filter(|o| !o.is_empty()) else {
                    return Task::none();
                };
                let status = match arboard::Clipboard::new() {
                    Ok(mut clipboard) => match clipboard.set_text(output.to_string()) {
                        Ok(()) => Status::success("Copied!"),
                        Err(e) => Status::error(format!("Copy failed: {e}")),
                    },
                    Err(e) => Status::error(format!("No clipboard: {e}")),
                };
                self.status = Some(status);
            }
            Message::AboutOpened => self.about_open = true,
            Message::AboutClosed => self.about_open = false,
            Message::OpenGithub => {
                open_url("https://github.com/RafaelQSantos-RQS/AppsettingsToEnv")
            }
            Message::OpenLinkedin => open_url("https://www.linkedin.com/in/rafael-queiroz-santos"),
        }

        Task::none()
    }

    pub(crate) fn view(&self) -> Element<'_, Message> {
        let panes = row![self.input_pane(), self.output_pane()]
            .spacing(SPACE_MD)
            .height(Fill);

        let header = row![
            space::horizontal(),
            labelled_button(ICON_INFO, "About", Message::AboutOpened, false),
        ]
        .spacing(SPACE_SM);

        let content = column![header, panes].spacing(SPACE_MD);
        let content = match &self.status {
            Some(status) => {
                let (glyph, color) = match status.kind {
                    StatusKind::Success => ("✓", SUCCESS),
                    StatusKind::Error => ("⚠", DANGER),
                    StatusKind::Info => ("•", muted()),
                };
                let bar = row![
                    text(glyph)
                        .size(FONT_SMALL)
                        .style(move |_theme| text::Style { color: Some(color) }),
                    text(&status.text)
                        .size(FONT_SMALL)
                        .style(move |_theme| text::Style { color: Some(color) }),
                ]
                .spacing(SPACE_SM);
                content.push(bar)
            }
            None => content,
        };

        let base = container(content)
            .width(Fill)
            .height(Fill)
            .padding(SPACE_LG)
            .style(root_style());

        if self.about_open {
            Self::about_modal(base.into())
        } else {
            base.into()
        }
    }

    fn input_pane(&self) -> Element<'_, Message> {
        let detected = !matches!(self.conversion, Conversion::Empty);
        let placeholder = if detected {
            self.direction.input_placeholder()
        } else {
            "Paste appsettings.json or ENV variables here..."
        };
        let title = if detected {
            self.direction.input_title()
        } else {
            "Input"
        };
        let editor = text_editor(&self.input)
            .placeholder(placeholder)
            .font(Font::MONOSPACE)
            .size(FONT_MONO)
            .padding(SPACE_MD)
            .height(Fill)
            .on_action(Message::InputEdited)
            .style(editor_style());

        let mut body = column![
            text(title).size(FONT_SMALL).style(muted_text()),
            container(editor).height(Fill),
        ]
        .spacing(SPACE_XS);
        if let Some(error) = self.conversion.error() {
            body = body.push(
                row![
                    text("⚠").size(FONT_SMALL).style(danger_text()),
                    text(format!("{} — {error}", self.direction.error_label()))
                        .size(FONT_SMALL)
                        .style(danger_text()),
                ]
                .spacing(SPACE_XS),
            );
        }

        let footer = row![
            space::horizontal(),
            labelled_button(ICON_UPLOAD, "Load file", Message::UploadRequested, false),
            labelled_button(ICON_TRASH, "Clear", Message::ClearRequested, false),
        ]
        .spacing(SPACE_SM)
        .align_y(Alignment::Center);

        column![
            container(body)
                .padding(SPACE_MD)
                .width(Fill)
                .height(Fill)
                .style(pane_style()),
            footer,
        ]
        .spacing(SPACE_SM)
        .width(Fill)
        .into()
    }

    fn output_pane(&self) -> Element<'_, Message> {
        let detected = !matches!(self.conversion, Conversion::Empty);
        let output = self.conversion.output().filter(|o| !o.is_empty());
        let value = match output {
            Some(output) => text(output)
                .font(Font::MONOSPACE)
                .size(FONT_MONO)
                .style(move |_theme| text::Style { color: Some(TEXT) }),
            None => {
                let placeholder = if detected {
                    self.direction.output_placeholder()
                } else {
                    "Converted result appears here..."
                };
                text(placeholder).size(FONT_MONO).style(muted_text())
            }
        };
        let body = scrollable(value.width(Fill)).height(Fill);

        let count = match self.conversion.count() {
            0 => String::new(),
            1 => "1 variable".to_string(),
            n => format!("{n} variables"),
        };

        let footer = row![
            text(count).size(FONT_SMALL).style(muted_text()),
            space::horizontal(),
            labelled_button(
                ICON_SAVE,
                self.direction.save_label(),
                Message::SaveRequested,
                false,
            ),
            labelled_button(ICON_COPY, "Copy", Message::CopyRequested, true),
        ]
        .spacing(SPACE_SM)
        .align_y(Alignment::Center);

        column![
            container(
                column![
                    text(if detected {
                        self.direction.output_title()
                    } else {
                        "Output"
                    })
                    .size(FONT_SMALL)
                    .style(muted_text()),
                    container(body).height(Fill),
                ]
                .spacing(SPACE_XS)
            )
            .padding(SPACE_MD)
            .width(Fill)
            .height(Fill)
            .style(pane_style()),
            footer,
        ]
        .spacing(SPACE_SM)
        .width(Fill)
        .into()
    }

    fn about_modal<'a>(base: Element<'a, Message>) -> Element<'a, Message> {
        let modal_card = container(
            column![
                row![
                    text("Appsettings To Env").size(20),
                    space::horizontal(),
                    button(tinted_icon(ICON_X, TEXT))
                        .on_press(Message::AboutClosed)
                        .padding(SPACE_XS)
                        .width(BUTTON_SIZE)
                        .height(BUTTON_SIZE)
                        .style(action_button_style(false)),
                ]
                .align_y(Alignment::Center),
                text("Convert appsettings.json to environment variables and back, in real time.")
                    .size(FONT_SMALL)
                    .style(muted_text()),
                container(space::vertical())
                    .height(1)
                    .width(Fill)
                    .style(move |_theme| container::Style {
                        background: Some(Background::Color(border_color())),
                        ..Default::default()
                    }),
                text("Author: RafaelQSantos-RQS").size(FONT_SMALL),
                container(
                    row![
                        labelled_button(ICON_GITHUB, "Open GitHub", Message::OpenGithub, false),
                        labelled_button(
                            ICON_LINKEDIN,
                            "Open LinkedIn",
                            Message::OpenLinkedin,
                            false
                        ),
                    ]
                    .spacing(SPACE_SM),
                )
                .width(Fill)
                .center_x(Fill),
            ]
            .spacing(SPACE_SM)
            .padding(SPACE_LG),
        )
        .width(420)
        .style(move |_theme| container::Style {
            background: Some(Background::Color(CANVAS)),
            border: Border {
                color: border_color(),
                width: 1.0,
                radius: 12.0.into(),
            },
            ..Default::default()
        });

        stack![
            base,
            opaque(
                mouse_area(
                    center(opaque(modal_card)).style(move |_theme| container::Style {
                        background: Some(Background::Color(Color {
                            a: 0.8,
                            ..Color::BLACK
                        })),
                        ..Default::default()
                    })
                )
                .on_press(Message::AboutClosed)
            ),
        ]
        .into()
    }
}

const FILE_EXTENSIONS: &[&str] = &["json", "env", "txt"];

async fn pick_file(
    filter: &'static str,
    extensions: &'static [&'static str],
) -> Option<Result<String, String>> {
    let path = rfd::FileDialog::new()
        .add_filter(filter, extensions)
        .pick_file()?;
    Some(std::fs::read_to_string(path).map_err(|e| e.to_string()))
}

async fn save_file(
    content: String,
    filter: &'static str,
    extension: &'static str,
    filename: &'static str,
) -> Option<Status> {
    let path = rfd::FileDialog::new()
        .add_filter(filter, &[extension])
        .set_file_name(filename)
        .save_file()?;
    Some(match std::fs::write(path, content) {
        Ok(()) => Status::success("Saved!"),
        Err(e) => Status::error(format!("Save failed: {e}")),
    })
}

fn open_url(url: &str) {
    let _ = std::process::Command::new("xdg-open").arg(url).spawn();
}

fn tinted_icon(bytes: &'static [u8], color: Color) -> Element<'static, Message> {
    svg(svg::Handle::from_memory(bytes))
        .width(16)
        .height(16)
        .style(move |_theme, _status| svg::Style { color: Some(color) })
        .into()
}

fn labelled_button(
    icon: &'static [u8],
    label: &'static str,
    message: Message,
    primary: bool,
) -> Element<'static, Message> {
    button(
        row![
            tinted_icon(icon, if primary { CANVAS } else { TEXT }),
            text(label).size(FONT_SMALL),
        ]
        .spacing(SPACE_XS)
        .align_y(Alignment::Center),
    )
    .on_press(message)
    .padding([SPACE_SM, SPACE_MD])
    .height(BUTTON_SIZE)
    .style(action_button_style(primary))
    .into()
}

#[cfg(test)]
mod tests {
    use super::App;

    #[test]
    fn set_input_updates_output_and_count() {
        let mut app = App::default();
        app.set_input(r#"{"A": {"B": "c"}, "Items": [1, 2]}"#);
        assert!(app.conversion.output().unwrap().contains("A__B=c"));
        assert_eq!(app.conversion.count(), 3);
    }
}
