//! Sunset Cloud: the community backend for Sunset players (`cloud/` in this repository, hosted on
//! Freebuff Sites). It stores the cosmetic each player wears, relays the public chat and takes
//! reports of messages.
//!
//! The player's account is a player id, a name and a private token, kept in `sunset-cloud.json`
//! beside `options.txt` ([`Account`]). Requests go through [`Transport`]: [`Http`] in the game, a
//! fake one in tests. The base address is `SUNSET_CLOUD_URL`, else [`sunset_addresses::CLOUD`].
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::fmt;
use std::io::Read;
use std::path::Path;
use std::time::Duration;

/// The file the linked account is kept in, beside `options.txt`.
pub const FILE: &str = "sunset-cloud.json";
/// Longest player name the server accepts.
pub const MAX_NAME: usize = 24;
/// Longest chat message the server accepts.
pub const MAX_BODY: usize = 256;
/// Longest report reason the server keeps.
pub const MAX_REASON: usize = 200;

/// A linked Sunset Cloud player: the name shown in chat, the id and the private token.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Account {
    pub player_id: String,
    pub name: String,
    pub token: String,
}

impl Account {
    /// The account kept in `dir`, if there is one.
    pub fn load(dir: &Path) -> Option<Self> {
        let mut text = String::new();
        std::fs::File::open(dir.join(FILE))
            .ok()?
            .take(64 << 10)
            .read_to_string(&mut text)
            .ok()?;
        let account: Account = serde_json::from_str(&text).ok()?;
        (!account.player_id.is_empty() && !account.token.is_empty()).then_some(account)
    }

    /// Keeps the account in `dir`: written to a part file first, then renamed.
    pub fn save(&self, dir: &Path) -> std::io::Result<()> {
        let text = serde_json::to_string_pretty(self).map_err(std::io::Error::other)?;
        std::fs::create_dir_all(dir)?;
        let part = dir.join(format!("{FILE}.part"));
        std::fs::write(&part, text + "\n")?;
        std::fs::rename(part, dir.join(FILE))
    }

    /// Forgets the account kept in `dir`.
    pub fn clear(dir: &Path) -> std::io::Result<()> {
        match std::fs::remove_file(dir.join(FILE)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }
}

/// Why a request did not succeed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// The connection failed, or the server could not be reached.
    Transport(String),
    /// A check before sending refused the input; nothing was sent.
    Invalid(String),
    /// The server refused: its HTTP status, short code and the sentence it gave.
    Api {
        status: u16,
        code: String,
        message: String,
    },
    /// The server's answer could not be read.
    Decode(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Transport(e) => write!(f, "Sunset Cloud is not reachable: {e}"),
            Error::Invalid(e) => f.write_str(e),
            Error::Api { message, .. } => f.write_str(message),
            Error::Decode(e) => write!(f, "Unreadable answer from Sunset Cloud: {e}"),
        }
    }
}

impl std::error::Error for Error {}

/// Where HTTP requests go: the game's [`Http`], or a fake one in tests.
pub trait Transport: Send + Sync {
    /// Sends one request and returns the status code and the body text. An error string means
    /// the request never got an answer.
    fn send(
        &self,
        method: &str,
        url: &str,
        token: Option<&str>,
        body: Option<&str>,
    ) -> Result<(u16, String), String>;
}

/// The real transport: one ureq agent with a timeout.
pub struct Http {
    agent: ureq::Agent,
}

impl Http {
    pub fn new() -> Self {
        Self {
            agent: ureq::AgentBuilder::new()
                .timeout(Duration::from_secs(15))
                .build(),
        }
    }
}

impl Default for Http {
    fn default() -> Self {
        Self::new()
    }
}

impl Transport for Http {
    fn send(
        &self,
        method: &str,
        url: &str,
        token: Option<&str>,
        body: Option<&str>,
    ) -> Result<(u16, String), String> {
        let mut request = match method {
            "GET" => self.agent.get(url),
            "POST" => self.agent.post(url),
            "PUT" => self.agent.put(url),
            other => return Err(format!("unsupported method {other}")),
        }
        .set("user-agent", "SunsetCloud/1.0");
        if let Some(token) = token {
            request = request.set("authorization", &format!("Bearer {token}"));
        }
        let result = match body {
            Some(body) => request
                .set("content-type", "application/json")
                .send_string(body),
            None => request.call(),
        };
        let response = match result {
            Ok(response) => response,
            Err(ureq::Error::Status(_, response)) => response,
            Err(ureq::Error::Transport(e)) => return Err(e.to_string()),
        };
        let status = response.status();
        let mut text = String::new();
        response
            .into_reader()
            .take(1 << 20)
            .read_to_string(&mut text)
            .map_err(|e| e.to_string())?;
        Ok((status, text))
    }
}

/// One message of the public chat.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatMessage {
    pub id: i64,
    pub name: String,
    pub body: String,
    pub at: i64,
}

/// One player and the cosmetic they picked (`None`: none).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerCosmetic {
    pub id: String,
    pub name: String,
    pub cosmetic: Option<String>,
}

/// What a report did: how many reports the message has now and whether it is hidden.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReportOutcome {
    pub reports: u32,
    pub hidden: bool,
}

/// Where Sunset Cloud lives: `SUNSET_CLOUD_URL` overrides it.
pub fn base_url() -> String {
    match std::env::var("SUNSET_CLOUD_URL") {
        Ok(url) if !url.trim().is_empty() => url.trim().trim_end_matches('/').to_owned(),
        _ => sunset_addresses::CLOUD.to_owned(),
    }
}

/// Whether `name` is a name the server accepts: 1 to 24 letters, numbers, spaces, `-` or `_`.
pub fn valid_name(name: &str) -> bool {
    let len = name.chars().count();
    (1..=MAX_NAME).contains(&len)
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_'))
}

fn call(
    transport: &dyn Transport,
    method: &str,
    base: &str,
    path: &str,
    token: Option<&str>,
    body: Option<&str>,
) -> Result<serde_json::Value, Error> {
    let url = format!("{}{path}", base.trim_end_matches('/'));
    let (status, text) = transport
        .send(method, &url, token, body)
        .map_err(Error::Transport)?;
    let value: serde_json::Value =
        serde_json::from_str(&text).unwrap_or(serde_json::Value::Null);
    if (200..300).contains(&status) {
        if value.is_null() {
            return Err(Error::Decode("empty answer".into()));
        }
        return Ok(value);
    }
    Err(Error::Api {
        status,
        code: value["error"].as_str().unwrap_or("").to_owned(),
        message: value["message"]
            .as_str()
            .unwrap_or("The server refused the request.")
            .to_owned(),
    })
}

/// Makes a new player with `name` and returns its account. The token in it is shown only here.
pub fn register(base: &str, transport: &dyn Transport, name: &str) -> Result<Account, Error> {
    let name = name.trim();
    if !valid_name(name) {
        return Err(Error::Invalid(
            "Use 1 to 24 letters, numbers, spaces, \"-\" or \"_\".".into(),
        ));
    }
    let body = serde_json::json!({ "name": name }).to_string();
    let value = call(transport, "POST", base, "/api/v1/register", None, Some(&body))?;
    let token = value["token"]
        .as_str()
        .ok_or_else(|| Error::Decode("no token".into()))?
        .to_owned();
    let player_id = value["player_id"]
        .as_str()
        .ok_or_else(|| Error::Decode("no player id".into()))?
        .to_owned();
    Ok(Account {
        player_id,
        name: name.to_owned(),
        token,
    })
}

/// The id and name the server has for a token.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Profile {
    pub player_id: String,
    pub name: String,
}

/// Looks up the player a token belongs to, so a token alone links the account.
pub fn me(base: &str, transport: &dyn Transport, token: &str) -> Result<Profile, Error> {
    let token = token.trim();
    if token.is_empty() {
        return Err(Error::Invalid("Paste your Sunset Cloud token first.".into()));
    }
    let value = call(transport, "GET", base, "/api/v1/me", Some(token), None)?;
    let player_id = value["player_id"]
        .as_str()
        .ok_or_else(|| Error::Decode("no player id".into()))?
        .to_owned();
    let name = value["name"]
        .as_str()
        .ok_or_else(|| Error::Decode("no name".into()))?
        .to_owned();
    Ok(Profile { player_id, name })
}

/// Stores the cosmetic `account` wears: a cosmetic id, or `None` for none.
pub fn set_cosmetic(
    base: &str,
    transport: &dyn Transport,
    account: &Account,
    cosmetic: Option<&str>,
) -> Result<(), Error> {
    if let Some(id) = cosmetic
        && (id.is_empty() || !id.chars().all(|c| c.is_ascii_lowercase() || c == '_'))
    {
        return Err(Error::Invalid(format!("Not a cosmetic id: {id}")));
    }
    let body = serde_json::json!({ "cosmetic": cosmetic }).to_string();
    call(
        transport,
        "PUT",
        base,
        "/api/v1/cosmetics",
        Some(&account.token),
        Some(&body),
    )?;
    Ok(())
}

/// Every stored player and their cosmetic.
pub fn players(base: &str, transport: &dyn Transport) -> Result<Vec<PlayerCosmetic>, Error> {
    let value = call(transport, "GET", base, "/api/v1/cosmetics", None, None)?;
    serde_json::from_value(value["players"].clone()).map_err(|e| Error::Decode(e.to_string()))
}

/// Chat messages after `since` (0 for all), oldest first.
pub fn messages(base: &str, transport: &dyn Transport, since: i64) -> Result<Vec<ChatMessage>, Error> {
    let since = since.max(0);
    let value = call(
        transport,
        "GET",
        base,
        &format!("/api/v1/chat?since={since}"),
        None,
        None,
    )?;
    serde_json::from_value(value["messages"].clone()).map_err(|e| Error::Decode(e.to_string()))
}

/// Sends one chat message from `account`, trimmed. Returns the stored message with its id.
pub fn send_message(
    base: &str,
    transport: &dyn Transport,
    account: &Account,
    body: &str,
) -> Result<ChatMessage, Error> {
    let body = body.trim();
    let len = body.chars().count();
    if len == 0 || len > MAX_BODY || body.chars().any(|c| c.is_control()) {
        return Err(Error::Invalid(format!(
            "Messages need 1 to {MAX_BODY} printable characters."
        )));
    }
    let json = serde_json::json!({ "body": body }).to_string();
    let value = call(
        transport,
        "POST",
        base,
        "/api/v1/chat",
        Some(&account.token),
        Some(&json),
    )?;
    Ok(ChatMessage {
        id: value["id"].as_i64().unwrap_or(0),
        name: value["name"].as_str().unwrap_or(&account.name).to_owned(),
        body: value["body"].as_str().unwrap_or(body).to_owned(),
        at: value["at"].as_i64().unwrap_or(0),
    })
}

/// Reports message `message_id` from `account` with `reason` (cut to [`MAX_REASON`] characters).
pub fn report(
    base: &str,
    transport: &dyn Transport,
    account: &Account,
    message_id: i64,
    reason: &str,
) -> Result<ReportOutcome, Error> {
    if message_id <= 0 {
        return Err(Error::Invalid("A message id is a positive number.".into()));
    }
    let reason: String = reason.trim().chars().take(MAX_REASON).collect();
    let body = serde_json::json!({ "message_id": message_id, "reason": reason }).to_string();
    let value = call(
        transport,
        "POST",
        base,
        "/api/v1/report",
        Some(&account.token),
        Some(&body),
    )?;
    Ok(ReportOutcome {
        reports: value["reports"].as_u64().unwrap_or(0) as u32,
        hidden: value["hidden"].as_bool().unwrap_or(false),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    struct Fake {
        answer: Result<(u16, String), String>,
        sent: Mutex<Vec<(String, String, Option<String>, Option<String>)>>,
    }

    impl Fake {
        fn new(status: u16, body: &str) -> Self {
            Self {
                answer: Ok((status, body.to_owned())),
                sent: Mutex::new(Vec::new()),
            }
        }

        fn down() -> Self {
            Self {
                answer: Err("connection refused".into()),
                sent: Mutex::new(Vec::new()),
            }
        }
    }

    impl Transport for Fake {
        fn send(
            &self,
            method: &str,
            url: &str,
            token: Option<&str>,
            body: Option<&str>,
        ) -> Result<(u16, String), String> {
            self.sent.lock().unwrap().push((
                method.to_owned(),
                url.to_owned(),
                token.map(str::to_owned),
                body.map(str::to_owned),
            ));
            self.answer.clone()
        }
    }

    const BASE: &str = "https://cloud.test";
    fn alice() -> Account {
        Account {
            player_id: "p1".into(),
            name: "Alice".into(),
            token: "sst_secret".into(),
        }
    }

    #[test]
    fn register_returns_the_account_the_server_made() {
        let fake = Fake::new(201, r#"{"ok":true,"player_id":"p1","token":"sst_secret"}"#);
        let account = register(BASE, &fake, " Alice ").unwrap();
        assert_eq!(account, alice());
        let sent = fake.sent.lock().unwrap();
        assert_eq!(sent[0].0, "POST");
        assert_eq!(sent[0].1, "https://cloud.test/api/v1/register");
        assert_eq!(sent[0].2, None);
        assert_eq!(sent[0].3.as_deref(), Some(r#"{"name":"Alice"}"#));
    }

    #[test]
    fn a_bad_name_is_refused_before_sending() {
        let fake = Fake::new(201, "{}");
        assert!(matches!(register(BASE, &fake, "  "), Err(Error::Invalid(_))));
        assert!(matches!(
            register(BASE, &fake, "a name that is much too long for the server"),
            Err(Error::Invalid(_))
        ));
        assert!(fake.sent.lock().unwrap().is_empty());
        assert!(valid_name("Alice_1"));
        assert!(!valid_name("Alice!"));
    }

    #[test]
    fn me_looks_up_the_player_of_a_token() {
        let fake = Fake::new(200, r#"{"ok":true,"player_id":"p1","name":"Alice"}"#);
        let profile = me(BASE, &fake, " sst_secret ").unwrap();
        assert_eq!(
            profile,
            Profile {
                player_id: "p1".into(),
                name: "Alice".into()
            }
        );
        let sent = fake.sent.lock().unwrap();
        assert_eq!(sent[0].0, "GET");
        assert_eq!(sent[0].1, "https://cloud.test/api/v1/me");
        assert_eq!(sent[0].2.as_deref(), Some("sst_secret"));
        assert_eq!(sent[0].3, None);
        drop(sent);
        assert!(matches!(me(BASE, &fake, "  "), Err(Error::Invalid(_))));
    }

    #[test]
    fn set_cosmetic_sends_the_token_and_the_choice() {
        let fake = Fake::new(200, r#"{"ok":true,"player_id":"p1","cosmetic":"aurora"}"#);
        set_cosmetic(BASE, &fake, &alice(), Some("aurora")).unwrap();
        let sent = fake.sent.lock().unwrap();
        assert_eq!(sent[0].0, "PUT");
        assert_eq!(sent[0].2.as_deref(), Some("sst_secret"));
        assert_eq!(sent[0].3.as_deref(), Some(r#"{"cosmetic":"aurora"}"#));
        drop(sent);
        set_cosmetic(BASE, &fake, &alice(), None).unwrap();
        assert_eq!(
            fake.sent.lock().unwrap()[1].3.as_deref(),
            Some(r#"{"cosmetic":null}"#)
        );
        assert!(matches!(
            set_cosmetic(BASE, &fake, &alice(), Some("Not An Id")),
            Err(Error::Invalid(_))
        ));
    }

    #[test]
    fn a_refusal_carries_the_servers_status_code_and_sentence() {
        let fake = Fake::new(429, r#"{"error":"too_fast","message":"Wait a moment before the next message."}"#);
        let error = send_message(BASE, &fake, &alice(), "hi").unwrap_err();
        assert_eq!(
            error,
            Error::Api {
                status: 429,
                code: "too_fast".into(),
                message: "Wait a moment before the next message.".into(),
            }
        );
        assert_eq!(error.to_string(), "Wait a moment before the next message.");
    }

    #[test]
    fn messages_and_players_are_read_from_the_answer() {
        let fake = Fake::new(
            200,
            r#"{"messages":[{"id":1,"name":"Alice","body":"Hi","at":10},{"id":2,"name":"Bob","body":"Hey","at":20}]}"#,
        );
        let list = messages(BASE, &fake, 1).unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(list[1].body, "Hey");
        assert_eq!(
            fake.sent.lock().unwrap()[0].1,
            "https://cloud.test/api/v1/chat?since=1"
        );

        let fake = Fake::new(
            200,
            r#"{"players":[{"id":"p1","name":"Alice","cosmetic":"aurora","updated_at":5},{"id":"p2","name":"Bob","cosmetic":null,"updated_at":4}]}"#,
        );
        let list = players(BASE, &fake).unwrap();
        assert_eq!(list[0].cosmetic.as_deref(), Some("aurora"));
        assert_eq!(list[1].cosmetic, None);
    }

    #[test]
    fn a_message_is_checked_before_sending() {
        let fake = Fake::new(201, "{}");
        assert!(matches!(
            send_message(BASE, &fake, &alice(), "   "),
            Err(Error::Invalid(_))
        ));
        assert!(matches!(
            send_message(BASE, &fake, &alice(), &"a".repeat(MAX_BODY + 1)),
            Err(Error::Invalid(_))
        ));
        assert!(matches!(
            send_message(BASE, &fake, &alice(), "line\nbreak"),
            Err(Error::Invalid(_))
        ));
        assert!(fake.sent.lock().unwrap().is_empty());
    }

    #[test]
    fn a_sent_message_gets_the_id_the_server_gave() {
        let fake = Fake::new(201, r#"{"ok":true,"id":7,"name":"Alice","body":"Hello","at":99}"#);
        let message = send_message(BASE, &fake, &alice(), " Hello ").unwrap();
        assert_eq!(
            message,
            ChatMessage {
                id: 7,
                name: "Alice".into(),
                body: "Hello".into(),
                at: 99
            }
        );
        assert_eq!(
            fake.sent.lock().unwrap()[0].3.as_deref(),
            Some(r#"{"body":"Hello"}"#)
        );
    }

    #[test]
    fn a_report_gives_the_count_and_whether_the_message_is_hidden() {
        let fake = Fake::new(200, r#"{"ok":true,"message_id":7,"reports":3,"hidden":true}"#);
        let outcome = report(BASE, &fake, &alice(), 7, " Spam ").unwrap();
        assert_eq!(
            outcome,
            ReportOutcome {
                reports: 3,
                hidden: true
            }
        );
        let sent = fake.sent.lock().unwrap();
        assert_eq!(sent[0].1, "https://cloud.test/api/v1/report");
        assert_eq!(sent[0].2.as_deref(), Some("sst_secret"));
        assert_eq!(
            sent[0].3.as_deref(),
            Some(r#"{"message_id":7,"reason":"Spam"}"#)
        );
        drop(sent);
        assert!(matches!(
            report(BASE, &fake, &alice(), 0, "x"),
            Err(Error::Invalid(_))
        ));
    }

    #[test]
    fn a_long_reason_is_cut_to_the_servers_limit() {
        let fake = Fake::new(200, r#"{"ok":true,"reports":1,"hidden":false}"#);
        report(BASE, &fake, &alice(), 7, &"x".repeat(MAX_REASON + 50)).unwrap();
        let sent = fake.sent.lock().unwrap();
        let body: serde_json::Value = serde_json::from_str(sent[0].3.as_deref().unwrap()).unwrap();
        assert_eq!(body["reason"].as_str().unwrap().len(), MAX_REASON);
    }

    #[test]
    fn a_server_that_is_down_is_a_transport_error() {
        let fake = Fake::down();
        assert!(matches!(
            players(BASE, &fake),
            Err(Error::Transport(_))
        ));
    }

    #[test]
    fn the_account_is_kept_in_the_folder_and_can_be_forgotten() {
        let dir = std::env::temp_dir().join(format!("sunset-cloud-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(Account::load(&dir), None);
        let alice = alice();
        alice.save(&dir).unwrap();
        assert_eq!(Account::load(&dir), Some(alice));
        Account::clear(&dir).unwrap();
        assert_eq!(Account::load(&dir), None);
        Account::clear(&dir).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }
}
