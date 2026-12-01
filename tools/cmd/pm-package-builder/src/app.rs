//! Talking to the running PianoMachine app.
//!
//! KaraokeMachine's `km-package-builder::app`, cut to the two calls PianoMachine needs: ask whether
//! the app is there, and send it a song to play. Plain HTTP to the app's `pm-api`.
//!
//! **A song is always sent, never named by its path.** KaraokeMachine hands a machine on this
//! computer a path, because a video song is hundreds of megabytes; a MIDI file is kilobytes, so one
//! route serves every address and the app never reads the curated folder.

use std::time::Duration;

use pm_api::Discovery;
use pm_api::dto::{ErrorDto, StateDto};
use pm_api::handlers::{ENTRY_FIELD, FILE_FIELD};
use pm_curation::words::Said;
use pm_pkg::SongEntry;

/// What went wrong reaching the app.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    /// The app could not be reached at all: it is not running, or runs on another port.
    #[error("PianoMachine is not answering at {url} ({source})")]
    Unreachable {
        /// The base URL that was tried.
        url: String,
        /// The transport failure.
        source: reqwest::Error,
    },
    /// The app answered, and said no, in its own words.
    #[error("{0}")]
    Refused(String),
    /// Something answered with what the app never says: another program on the port.
    #[error("PianoMachine answered {status}: {body}")]
    Unexpected {
        /// HTTP status.
        status: u16,
        /// Whatever it said.
        body: String,
    },
}

impl AppError {
    /// What a page says about this, in the language it is drawn in.
    ///
    /// [`Self::Refused`] is the app's own sentence, shown as it arrived: another process worded it,
    /// and this tool has no key for it.
    pub fn said(&self) -> Said {
        match self {
            Self::Unreachable { url, source } => Said::new("app-error-unreachable")
                .with("url", url)
                .with("why", source),
            Self::Refused(said) => Said::new("app-error-refused").with("reason", said),
            Self::Unexpected { status, body } => Said::new("app-error-unexpected")
                .with("status", status)
                .with("body", body),
        }
    }
}

/// A client for one PianoMachine app.
#[derive(Debug, Clone)]
pub struct Client {
    http: reqwest::Client,
    base: String,
}

impl Client {
    /// A client pointed at a base URL such as `http://127.0.0.1:7370`.
    pub fn new(base: &str) -> Self {
        Self {
            // Short, because a page waits on every one of these: an app that is not running should
            // say so at once, and a song is kilobytes.
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(5))
                .build()
                .unwrap_or_default(),
            base: base.trim().trim_end_matches('/').to_owned(),
        }
    }

    /// The base URL this client uses.
    pub fn base(&self) -> &str {
        &self.base
    }

    /// Whether the app is there, and what it says about itself.
    pub async fn discover(&self) -> Result<Discovery, AppError> {
        let url = format!("{}/api/v1/discover", self.base);
        let response = self
            .http
            .get(&url)
            .send()
            .await
            .map_err(|source| self.unreachable(source))?;
        let discovery: Discovery = self.decode(response).await?;
        if discovery.app != pm_api::discover::APP {
            return Err(AppError::Unexpected {
                status: 200,
                body: format!("an app called {}", discovery.app),
            });
        }
        Ok(discovery)
    }

    /// Sends a song, its MIDI file and its package entry, and asks the app to play it.
    ///
    /// Answers the title the app plays.
    pub async fn play_upload(&self, midi: Vec<u8>, entry: &SongEntry) -> Result<String, AppError> {
        let url = format!("{}/api/v1/debug/play-upload", self.base);
        let entry = serde_json::to_string(entry).map_err(|e| AppError::Unexpected {
            status: 0,
            body: e.to_string(),
        })?;
        let form = reqwest::multipart::Form::new()
            .text(ENTRY_FIELD, entry)
            .part(
                FILE_FIELD,
                reqwest::multipart::Part::bytes(midi).file_name("song.mid"),
            );
        let response = self
            .http
            .post(&url)
            .multipart(form)
            .send()
            .await
            .map_err(|source| self.unreachable(source))?;
        let state: StateDto = self.decode(response).await?;
        Ok(state.now_playing.map(|now| now.title).unwrap_or_default())
    }

    fn unreachable(&self, source: reqwest::Error) -> AppError {
        AppError::Unreachable {
            url: self.base.clone(),
            source: source.without_url(),
        }
    }

    /// The body as `T` on a success; the app's refusal, in its words, on a failure it explains.
    async fn decode<T: serde::de::DeserializeOwned>(
        &self,
        response: reqwest::Response,
    ) -> Result<T, AppError> {
        let status = response.status();
        let body = response
            .text()
            .await
            .map_err(|source| self.unreachable(source))?;
        if status.is_success() {
            return serde_json::from_str(&body).map_err(|_| AppError::Unexpected {
                status: status.as_u16(),
                body: shorten(&body),
            });
        }
        match serde_json::from_str::<ErrorDto>(&body) {
            Ok(error) if !error.message.is_empty() => Err(AppError::Refused(error.message)),
            _ => Err(AppError::Unexpected {
                status: status.as_u16(),
                body: shorten(&body),
            }),
        }
    }
}

/// A body short enough for a toast.
fn shorten(body: &str) -> String {
    let body = body.trim();
    match body.char_indices().nth(200) {
        Some((at, _)) => format!("{}…", &body[..at]),
        None => body.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use pm_api::testing::TestMachine;

    use super::*;

    fn entry() -> SongEntry {
        serde_json::from_str(
            r#"{"number":1,"title":"Ode","default_transpose":3,
                "parts":[{"name":"Melody","program":0,"selectors":[{"channel":0}]}]}"#,
        )
        .expect("entry")
    }

    #[test]
    fn the_base_loses_its_trailing_slash() {
        assert_eq!(
            Client::new(" http://127.0.0.1:7370/ ").base(),
            "http://127.0.0.1:7370"
        );
    }

    #[tokio::test]
    async fn a_song_reaches_the_app_with_its_entry_and_the_app_is_discovered() {
        let machine = Arc::new(TestMachine::default());
        let server = pm_api::Server::start(0, Arc::clone(&machine) as Arc<dyn pm_api::Controller>)
            .expect("server");
        let client = Client::new(&pm_api::connect::loopback_url(server.port()));

        let found = client.discover().await.expect("discovered");
        assert_eq!(found.port, server.port());

        let title = client
            .play_upload(b"MThd".to_vec(), &entry())
            .await
            .expect("played");
        assert_eq!(title, "Ode");
        let played = machine.played.lock().expect("lock");
        assert_eq!(played[0].0, b"MThd");
        assert_eq!(played[0].1, entry());
        drop(played);
        drop(server);
    }

    #[tokio::test]
    async fn the_apps_refusal_is_said_in_its_words() {
        let machine = TestMachine {
            refuse: Some(pm_api::ControlError::Rejected("cannot play Ode".to_owned())),
            ..TestMachine::default()
        };
        let server = pm_api::Server::start(0, Arc::new(machine)).expect("server");
        let client = Client::new(&pm_api::connect::loopback_url(server.port()));
        let refused = client.play_upload(b"MThd".to_vec(), &entry()).await;
        assert!(matches!(refused, Err(AppError::Refused(why)) if why == "cannot play Ode"));
        drop(server);
    }

    #[tokio::test]
    async fn no_app_running_is_unreachable() {
        // A port nothing listens on: bound, read, and let go.
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .and_then(|l| l.local_addr())
            .expect("port")
            .port();
        let client = Client::new(&pm_api::connect::loopback_url(port));
        assert!(matches!(
            client.discover().await,
            Err(AppError::Unreachable { .. })
        ));
    }
}
