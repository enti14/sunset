//! Sunset Cloud: the chat page with the account link (token or a new account) and the report
//! button of each message. The page keeps what is typed and shown; the game does the requests
//! (`sunset-cloud`) and tells the page their answers (`OptionsUi::cloud_*`).
#![allow(clippy::wildcard_imports)]

use super::*;

/// Longest player name the server accepts.
const MAX_NAME: usize = 24;

/// Whether `name` is a name the server accepts: 1 to 24 letters, numbers, spaces, `-` or `_`.
fn valid_name(name: &str) -> bool {
    let len = name.chars().count();
    (1..=MAX_NAME).contains(&len)
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_'))
}

/// The text boxes of the Sunset Cloud page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CloudField {
    Token,
    Name,
    Message,
    Reason,
}

impl CloudField {
    pub const ALL: [CloudField; 4] = [
        CloudField::Token,
        CloudField::Name,
        CloudField::Message,
        CloudField::Reason,
    ];

    /// The label beside the box.
    pub fn label(self) -> &'static str {
        match self {
            CloudField::Token => "Token",
            CloudField::Name => "Player name",
            CloudField::Message => "Message",
            CloudField::Reason => "Reason (optional)",
        }
    }
}

/// One chat message as the page shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CloudMessage {
    pub id: i64,
    pub name: String,
    pub body: String,
}

/// What the page asks of the game: one request to Sunset Cloud.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CloudAction {
    /// The page opened: read the linked account and its chat.
    Open,
    /// Link the account a token belongs to.
    Link(String),
    /// Make a new account with this player name, then link it.
    Register(String),
    /// Forget the linked account on this computer.
    Unlink,
    /// Read the chat again.
    Refresh,
    /// Send this message.
    Send(String),
    /// Report message `id`, with this reason.
    Report { id: i64, reason: String },
}

/// The Sunset Cloud page's state.
pub struct CloudPage {
    /// The linked account's name, when one is linked.
    pub account: Option<String>,
    pub messages: Vec<CloudMessage>,
    pub status: Option<String>,
    pub busy: bool,
    box_token: ui::EditBox,
    box_name: ui::EditBox,
    box_message: ui::EditBox,
    box_reason: ui::EditBox,
    pub(super) focused: Option<CloudField>,
    pub(super) actions: Vec<CloudAction>,
}

impl Default for CloudPage {
    fn default() -> Self {
        let edit = |max: usize| {
            let mut e = ui::EditBox::new(0.0, 0.0, 244.0, 20.0);
            e.max_length = max;
            e.focused = false;
            e
        };
        Self {
            account: None,
            messages: Vec::new(),
            status: None,
            busy: false,
            box_token: edit(128),
            box_name: edit(MAX_NAME),
            box_message: edit(256),
            box_reason: edit(200),
            focused: None,
            actions: Vec::new(),
        }
    }
}

impl CloudPage {
    pub(super) fn field(&self, kind: CloudField) -> &ui::EditBox {
        match kind {
            CloudField::Token => &self.box_token,
            CloudField::Name => &self.box_name,
            CloudField::Message => &self.box_message,
            CloudField::Reason => &self.box_reason,
        }
    }

    pub(super) fn field_mut(&mut self, kind: CloudField) -> &mut ui::EditBox {
        match kind {
            CloudField::Token => &mut self.box_token,
            CloudField::Name => &mut self.box_name,
            CloudField::Message => &mut self.box_message,
            CloudField::Reason => &mut self.box_reason,
        }
    }

    pub(super) fn focus(&mut self, kind: Option<CloudField>) {
        for k in CloudField::ALL {
            self.field_mut(k).focused = false;
        }
        if let Some(k) = kind {
            let field = self.field_mut(k);
            field.focused = true;
            field.reset_blink();
        }
        self.focused = kind;
    }

    pub(super) fn type_text(&mut self, text: &str) {
        if let Some(kind) = self.focused {
            self.field_mut(kind).insert_text(text);
        }
    }

    /// Closes the page: no box keeps the focus; the next open reads the account again.
    pub(super) fn reset(&mut self) {
        self.focus(None);
        self.status = None;
        self.busy = false;
    }

    /// Applies one request's answer from the game.
    pub(super) fn apply_answer(&mut self, answer: &CloudAnswer) {
        match answer {
            CloudAnswer::Account(account) => {
                self.account = account.clone();
                if account.is_none() {
                    self.messages.clear();
                }
                self.status = None;
                self.busy = false;
            }
            CloudAnswer::Messages(messages) => {
                self.messages = messages.clone();
                self.busy = false;
            }
            CloudAnswer::Status { text, busy } => {
                self.status = Some(text.clone());
                self.busy = *busy;
            }
            CloudAnswer::Error(text) => {
                self.status = Some(text.clone());
                self.busy = false;
            }
        }
    }
}

/// What the game tells the page after a request to Sunset Cloud.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CloudAnswer {
    /// The linked account's name, or None for no linked account.
    Account(Option<String>),
    Messages(Vec<CloudMessage>),
    /// A line under the buttons; `busy` while a request is on its way.
    Status { text: String, busy: bool },
    Error(String),
}

impl OptionsUi {
    /// What Sunset Cloud asks of the game since the last call.
    pub fn take_cloud_actions(&mut self) -> Vec<CloudAction> {
        std::mem::take(&mut self.cloud.actions)
    }

    /// Sunset Cloud answered: the linked account (or none), the chat, a line, or why not.
    pub fn cloud_answer(&mut self, answer: CloudAnswer) {
        self.cloud.apply_answer(&answer);
        self.relayout();
    }

    /// The page's rows.
    pub(super) fn cloud_rows(&self) -> Vec<Row> {
        let page = &self.cloud;
        let mut rows = Vec::new();
        if let Some(account) = &page.account {
            rows.push(Row::Note(format!("Linked as {account}")));
            rows.push(Row::Buttons(
                button(
                    0.0,
                    0.0,
                    150.0,
                    Text::literal("Refresh Chat"),
                    Act::CloudRefresh,
                ),
                Some(button(
                    0.0,
                    0.0,
                    150.0,
                    Text::literal("Unlink Account"),
                    Act::CloudUnlink,
                )),
            ));
            rows.push(Row::Heading("Chat".into()));
            if page.messages.is_empty() {
                rows.push(Row::Note(if page.busy {
                    "Loading...".into()
                } else {
                    "No messages yet.".into()
                }));
            }
            for message in &page.messages {
                rows.push(Row::Paragraph(format!(
                    "#{} {}: {}",
                    message.id, message.name, message.body
                )));
                rows.push(Row::Buttons(
                    button(
                        0.0,
                        0.0,
                        150.0,
                        Text::literal("Report Message"),
                        Act::CloudReport(message.id),
                    ),
                    None,
                ));
            }
            rows.push(Row::CloudField(CloudField::Reason));
            rows.push(Row::CloudField(CloudField::Message));
            rows.push(Row::Buttons(
                button(
                    0.0,
                    0.0,
                    310.0,
                    Text::literal("Send Message"),
                    Act::CloudSend,
                ),
                None,
            ));
        } else {
            rows.push(Row::Paragraph(
                "Link your Sunset Cloud account to chat under your name and report bad messages. Copy your token from the Sunset Cloud website and paste it here, or create a new account with your player name."
                    .into(),
            ));
            rows.push(Row::CloudField(CloudField::Token));
            rows.push(Row::Buttons(
                button(
                    0.0,
                    0.0,
                    310.0,
                    Text::literal("Link Token"),
                    Act::CloudLink,
                ),
                None,
            ));
            rows.push(Row::CloudField(CloudField::Name));
            rows.push(Row::Buttons(
                button(
                    0.0,
                    0.0,
                    310.0,
                    Text::literal("Create Account"),
                    Act::CloudCreate,
                ),
                None,
            ));
        }
        if let Some(status) = &page.status {
            rows.push(Row::Note(status.clone()));
        }
        rows
    }

    /// A press of one of the page's buttons: asks the game for the request.
    pub(super) fn cloud_button(&mut self, act: &Act) {
        match act {
            Act::CloudLink => {
                let token = self.cloud.box_token.value.trim().to_owned();
                if token.is_empty() {
                    self.cloud.status = Some("Paste your token first.".into());
                } else if !self.cloud.busy {
                    self.cloud.busy = true;
                    self.cloud.status = Some("Linking...".into());
                    self.cloud.actions.push(CloudAction::Link(token));
                }
            }
            Act::CloudCreate => {
                let name = self.cloud.box_name.value.trim().to_owned();
                if !valid_name(&name) {
                    self.cloud.status = Some(
                        "Use 1 to 24 letters, numbers, spaces, \"-\" or \"_\".".into(),
                    );
                } else if !self.cloud.busy {
                    self.cloud.busy = true;
                    self.cloud.status = Some("Creating the account...".into());
                    self.cloud.actions.push(CloudAction::Register(name));
                }
            }
            Act::CloudUnlink => {
                if !self.cloud.busy {
                    self.cloud.busy = true;
                    self.cloud.status = Some("Unlinking...".into());
                    self.cloud.actions.push(CloudAction::Unlink);
                }
            }
            Act::CloudRefresh => {
                if self.cloud.account.is_some() && !self.cloud.busy {
                    self.cloud.busy = true;
                    self.cloud.status = Some("Loading...".into());
                    self.cloud.actions.push(CloudAction::Refresh);
                }
            }
            Act::CloudSend => {
                let body = self.cloud.box_message.value.trim().to_owned();
                if body.is_empty() {
                    self.cloud.status = Some("Write a message first.".into());
                } else if self.cloud.account.is_some() && !self.cloud.busy {
                    self.cloud.busy = true;
                    self.cloud.status = Some("Sending...".into());
                    self.cloud.actions.push(CloudAction::Send(body));
                    let field = &mut self.cloud.box_message;
                    field.set_value("");
                }
            }
            Act::CloudReport(id) => {
                let reason = self.cloud.box_reason.value.trim().to_owned();
                if self.cloud.account.is_some() && !self.cloud.busy {
                    self.cloud.busy = true;
                    self.cloud.status = Some("Reporting...".into());
                    self.cloud.actions.push(CloudAction::Report { id: *id, reason });
                }
            }
            _ => return,
        }
        self.relayout();
    }

    /// Enter in a box: link, create, send, or leave the box.
    pub(super) fn cloud_submit(&mut self) -> bool {
        let Some(kind) = self.cloud.focused else {
            return false;
        };
        match kind {
            CloudField::Token => self.cloud_button(&Act::CloudLink),
            CloudField::Name => self.cloud_button(&Act::CloudCreate),
            CloudField::Message => self.cloud_button(&Act::CloudSend),
            CloudField::Reason => {
                self.cloud.focus(Some(CloudField::Message));
            }
        }
        true
    }

    /// A click on the page: takes the focus of a box it landed on, or leaves the box.
    pub(super) fn cloud_click(
        &mut self,
        atlas: &HudAtlas,
        x: f32,
        y: f32,
        top: f32,
        bottom: f32,
    ) -> bool {
        let kinds: Vec<CloudField> = if self.cloud.account.is_some() {
            vec![CloudField::Reason, CloudField::Message]
        } else {
            vec![CloudField::Token, CloudField::Name]
        };
        for kind in kinds {
            let field = self.cloud.field(kind);
            let hit = ui::hovered((x, y), field.x, field.y, field.width, field.height)
                && y >= top
                && y < bottom;
            if hit {
                self.cloud.focus(Some(kind));
                let field = self.cloud.field_mut(kind);
                field.click(atlas, x, false, false);
                return true;
            }
        }
        self.cloud.focus(None);
        false
    }

    /// Whether `(x, y)` is on the focused box.
    pub(super) fn cloud_field_at(&self, x: f32, y: f32) -> bool {
        self.cloud.focused.is_some_and(|kind| {
            let field = self.cloud.field(kind);
            field.focused
                && x >= field.x
                && x < field.x + field.width
                && y >= field.y
                && y < field.y + field.height
        })
    }

    /// The focused box's value, cursor, selection and limit.
    pub(super) fn cloud_focused_text(&self) -> Option<(String, (usize, usize), usize)> {
        let field = self.cloud.field(self.cloud.focused?);
        Some((field.value.clone(), (field.cursor, field.highlight), field.max_length))
    }

    /// Sets the focused box's text and selection (the on-screen keyboard on Android).
    pub(super) fn cloud_set_text(&mut self, text: &str, cursor: usize, anchor: usize) {
        let Some(kind) = self.cloud.focused else {
            return;
        };
        let field = self.cloud.field_mut(kind);
        if field.value != text {
            field.set_value(text);
        }
        field.set_cursor(anchor, false);
        field.set_cursor(cursor, true);
    }

    /// A key or typed text in the focused box.
    pub(super) fn cloud_key(
        &mut self,
        key: winit::keyboard::KeyCode,
        text: Option<&str>,
    ) -> bool {
        use winit::keyboard::KeyCode as K;
        let Some(kind) = self.cloud.focused else {
            return false;
        };
        if matches!(key, K::Enter | K::NumpadEnter) {
            return self.cloud_submit();
        }
        if key == K::Escape || key == K::Tab {
            self.cloud.focus(None);
            self.relayout();
            return false;
        }
        let field = self.cloud.field_mut(kind);
        if !field.key(key, false, false)
            && let Some(t) = text
        {
            let typed: String = t.chars().filter(|c| !c.is_control()).collect();
            if !typed.is_empty() {
                field.insert_text(&typed);
            }
        }
        field.reset_blink();
        true
    }

    /// Ctrl+A/C/V/X in the focused box.
    pub(super) fn cloud_shortcut(
        &mut self,
        shortcut: crate::clipboard::EditShortcut,
        clipboard: &mut dyn crate::clipboard::Clipboard,
    ) -> bool {
        let Some(kind) = self.cloud.focused else {
            return false;
        };
        self.cloud.field_mut(kind).shortcut(shortcut, clipboard)
    }

    /// Draws the page's boxes where the last layout put them.
    pub(super) fn draw_cloud_fields(
        &mut self,
        batch: &mut HudBatch,
        atlas: &HudAtlas,
        top: f32,
        bottom: f32,
    ) {
        let kinds: Vec<CloudField> = if self.cloud.account.is_some() {
            vec![CloudField::Reason, CloudField::Message]
        } else {
            vec![CloudField::Token, CloudField::Name]
        };
        for kind in kinds {
            let mut field = self.cloud.field(kind).clone();
            field.focused = self.cloud.focused == Some(kind);
            if field.y >= top && field.y + field.height <= bottom {
                field.draw(batch, atlas, None);
            }
            *self.cloud.field_mut(kind) = field;
        }
    }
}
