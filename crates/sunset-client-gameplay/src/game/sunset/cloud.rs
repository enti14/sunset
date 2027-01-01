//! Sunset Cloud in the game: the chat page's requests to the backend (`sunset-cloud`) run on a
//! thread of their own; their answers come back through a channel (`poll_cloud`) and go into
//! `OptionsUi::cloud_answer`.
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Sender, channel};
use sunset_client::options_ui::{CloudAction, CloudAnswer, CloudMessage};
use sunset_cloud::Account;

/// What a Sunset Cloud request thread sends back to the game's thread.
pub(in crate::game) enum CloudResult {
    Answer(CloudAnswer),
}

impl crate::game::ClientGame<'_> {
    /// Where `sunset-cloud.json` is: beside options.txt.
    fn cloud_dir() -> PathBuf {
        Self::options_path()
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_default()
    }

    fn cloud_sender(&mut self) -> Sender<CloudResult> {
        let (tx, _) = self
            .client
            .cloud_results
            .get_or_insert_with(|| channel::<CloudResult>());
        tx.clone()
    }

    /// Runs one request the Sunset Cloud page asked for. Requests go to a thread of their own.
    pub(in crate::game) fn cloud_action(&mut self, action: CloudAction) {
        let dir = Self::cloud_dir();
        let base = sunset_cloud::base_url();
        let tx = self.cloud_sender();
        match action {
            CloudAction::Open => match Account::load(&dir) {
                Some(account) => {
                    let _ = tx.send(CloudResult::Answer(CloudAnswer::Account(Some(
                        account.name,
                    ))));
                    self.cloud_fetch_messages(tx, base);
                }
                None => {
                    let _ = tx.send(CloudResult::Answer(CloudAnswer::Account(None)));
                }
            },
            CloudAction::Link(token) => {
                let dir = dir.clone();
                self.cloud_spawn(move || {
                    let http = sunset_cloud::Http::new();
                    let answer = match sunset_cloud::me(&base, &http, &token) {
                        Ok(profile) => {
                            let account = Account {
                                player_id: profile.player_id,
                                name: profile.name,
                                token: token.trim().to_owned(),
                            };
                            match account.save(&dir) {
                                Ok(()) => CloudAnswer::Account(Some(account.name)),
                                Err(e) => {
                                    CloudAnswer::Error(format!("Could not keep the account: {e}"))
                                }
                            }
                        }
                        Err(e) => CloudAnswer::Error(e.to_string()),
                    };
                    let _ = tx.send(CloudResult::Answer(answer));
                    if Account::load(&dir).is_some() {
                        send_refreshed_messages(&base, &tx);
                    }
                });
            }
            CloudAction::Register(name) => {
                let dir = dir.clone();
                self.cloud_spawn(move || {
                    let http = sunset_cloud::Http::new();
                    let answer = match sunset_cloud::register(&base, &http, &name) {
                        Ok(account) => match account.save(&dir) {
                            Ok(()) => CloudAnswer::Account(Some(account.name)),
                            Err(e) => {
                                CloudAnswer::Error(format!("Could not keep the account: {e}"))
                            }
                        },
                        Err(e) => CloudAnswer::Error(e.to_string()),
                    };
                    let _ = tx.send(CloudResult::Answer(answer));
                    if Account::load(&dir).is_some() {
                        send_refreshed_messages(&base, &tx);
                    }
                });
            }
            CloudAction::Unlink => {
                let answer = match Account::clear(&dir) {
                    Ok(()) => CloudAnswer::Account(None),
                    Err(e) => CloudAnswer::Error(format!("Could not forget the account: {e}")),
                };
                let _ = tx.send(CloudResult::Answer(answer));
            }
            CloudAction::Refresh => {
                if Account::load(&dir).is_some() {
                    self.cloud_fetch_messages(tx, base);
                } else {
                    let _ = tx.send(CloudResult::Answer(CloudAnswer::Account(None)));
                }
            }
            CloudAction::Send(body) => {
                let Some(account) = Account::load(&dir) else {
                    let _ = tx.send(CloudResult::Answer(CloudAnswer::Error(
                        "Link your account first.".into(),
                    )));
                    return;
                };
                self.cloud_spawn(move || {
                    let http = sunset_cloud::Http::new();
                    match sunset_cloud::send_message(&base, &http, &account, &body) {
                        Ok(_) => {
                            let _ = tx.send(CloudResult::Answer(CloudAnswer::Status {
                                text: "Message sent.".into(),
                                busy: false,
                            }));
                            send_refreshed_messages(&base, &tx);
                        }
                        Err(e) => {
                            let _ =
                                tx.send(CloudResult::Answer(CloudAnswer::Error(e.to_string())));
                        }
                    }
                });
            }
            CloudAction::Report { id, reason } => {
                let Some(account) = Account::load(&dir) else {
                    let _ = tx.send(CloudResult::Answer(CloudAnswer::Error(
                        "Link your account first.".into(),
                    )));
                    return;
                };
                self.cloud_spawn(move || {
                    let http = sunset_cloud::Http::new();
                    match sunset_cloud::report(&base, &http, &account, id, &reason) {
                        Ok(outcome) => {
                            let text = if outcome.hidden {
                                format!(
                                    "Report sent ({} reports). The message is hidden now.",
                                    outcome.reports
                                )
                            } else {
                                format!("Report sent ({} reports).", outcome.reports)
                            };
                            let _ = tx.send(CloudResult::Answer(CloudAnswer::Status {
                                text,
                                busy: false,
                            }));
                            send_refreshed_messages(&base, &tx);
                        }
                        Err(e) => {
                            let _ =
                                tx.send(CloudResult::Answer(CloudAnswer::Error(e.to_string())));
                        }
                    }
                });
            }
        }
    }

    /// Reads the chat again, on a thread of its own.
    fn cloud_fetch_messages(&mut self, tx: Sender<CloudResult>, base: String) {
        self.cloud_spawn(move || {
            send_refreshed_messages(&base, &tx);
        });
    }

    /// Starts a request thread; a thread that cannot start reports it to the page.
    fn cloud_spawn(&mut self, job: impl FnOnce() + Send + 'static) {
        let tx = self.cloud_sender();
        if let Err(e) = std::thread::Builder::new()
            .name("sunset cloud".into())
            .spawn(job)
        {
            let _ = tx.send(CloudResult::Answer(CloudAnswer::Error(format!(
                "Could not start the request: {e}"
            ))));
        }
    }

    /// Reads the answers that came since the last frame into the page (every frame while the
    /// options screen draws, from `draw_options`).
    pub(in crate::game) fn poll_cloud(&mut self) {
        let answers: Vec<CloudAnswer> = {
            let Some((_, rx)) = self.client.cloud_results.as_ref() else {
                return;
            };
            let mut answers = Vec::new();
            while let Ok(CloudResult::Answer(answer)) = rx.try_recv() {
                answers.push(answer);
            }
            answers
        };
        let mut linked = false;
        for answer in answers {
            if matches!(&answer, CloudAnswer::Account(Some(_))) {
                linked = true;
            }
            self.client.chat_ui.options.cloud_answer(answer);
        }
        if linked {
            // The cosmetic choice is with the linked account: store it now.
            self.publish_cosmetic();
        }
    }
}

/// Reads the chat and sends it to the game's thread. Called on a request thread.
fn send_refreshed_messages(base: &str, tx: &Sender<CloudResult>) {
    let http = sunset_cloud::Http::new();
    match sunset_cloud::messages(base, &http, 0) {
        Ok(list) => {
            let messages: Vec<CloudMessage> = list
                .into_iter()
                .map(|m| CloudMessage {
                    id: m.id,
                    name: m.name,
                    body: m.body,
                })
                .collect();
            let _ = tx.send(CloudResult::Answer(CloudAnswer::Messages(messages)));
        }
        Err(e) => {
            let _ = tx.send(CloudResult::Answer(CloudAnswer::Error(e.to_string())));
        }
    }
}
