//! Talking to a song library: asking what answers at an address, checking its code, and sending
//! it a package.
//!
//! The library half of KaraokeMachine's `km-package-builder::app` (`discover`, `upload_package`),
//! beside [`crate::app`], which only plays a song on the app on this computer. **A package goes to
//! a library and never to an app** (`docs/decisions/curation.md`, "The Builder sends packages to a
//! song library"): what answers `/api/v1/discover` must say `pm-library`, or nothing is sent.
//!
//! The code goes in `x-pm-code`, as every program gives the app's. A library on this computer asks
//! none, by the API's own rule, so an empty code is sent as no header.

use std::time::Duration;

use pm_api::API_PATH;
use pm_api::ApiError;
use pm_api::dto::{DiscoveryDto, ErrorDto, ReportDto};
use pm_api::handlers::FILE_FIELD;
use pm_curation::words::Said;

/// The `/discover` path, under the address: `pm-api`'s to state, as KaraokeMachine's Builder
/// takes its paths from `km-api`.
const DISCOVER: &str = pm_api::server::DISCOVER_PATH;

/// How long a package may take to arrive: minutes, as KaraokeMachine's upload allows, since a
/// songbook of thousands of songs is tens of megabytes over a house's Wi-Fi. Every other request
/// waits [`Client::new`]'s few seconds.
const UPLOAD_TIMEOUT: Duration = Duration::from_secs(15 * 60);

/// What went wrong with a song library.
#[derive(Debug, thiserror::Error)]
pub enum LibraryError {
    /// Nothing answered at the address.
    #[error("no song library is answering at {url} ({source})")]
    Unreachable {
        /// The address tried.
        url: String,
        /// The transport failure.
        source: reqwest::Error,
    },
    /// Something answered, and is not a song library: an app, or another program.
    #[error("{url} is not a song library ({app})")]
    NotALibrary {
        /// The address tried.
        url: String,
        /// What it says it is; empty when it said nothing a library says.
        app: String,
    },
    /// A song library answered, but not the one chosen.
    #[error("another song library answers at {url}")]
    AnotherLibrary {
        /// The address tried.
        url: String,
    },
    /// The library did not take the code: none was given, or not its own.
    #[error("the library at {url} refused the code")]
    WrongCode {
        /// The address tried.
        url: String,
    },
    /// Too many wrong codes lately, so the library refuses for a minute.
    #[error("too many wrong codes at {url}")]
    TooManyTries {
        /// The address tried.
        url: String,
    },
    /// The library read the request and would not do it, in its own words.
    #[error("{0}")]
    Refused(String),
    /// An answer no library gives.
    #[error("the library answered {status}: {body}")]
    Unexpected {
        /// HTTP status.
        status: u16,
        /// Whatever it said.
        body: String,
    },
}

impl LibraryError {
    /// What a page says about this, in the language it is drawn in. [`Self::Refused`] is the
    /// library's own sentence, shown as it arrived.
    pub fn said(&self) -> Said {
        match self {
            Self::Unreachable { url, source } => Said::new("library-error-unreachable")
                .with("url", url)
                .with("why", source),
            Self::NotALibrary { url, app } if app == pm_api::discover::APP => {
                Said::new("library-error-an-app").with("url", url)
            }
            Self::NotALibrary { url, .. } => {
                Said::new("library-error-not-a-library").with("url", url)
            }
            Self::AnotherLibrary { url } => Said::new("library-error-another").with("url", url),
            Self::WrongCode { url } => Said::new("library-error-wrong-code").with("url", url),
            Self::TooManyTries { url } => Said::new("library-error-too-many").with("url", url),
            Self::Refused(said) => Said::new("library-error-refused").with("reason", said),
            Self::Unexpected { status, body } => Said::new("library-error-unexpected")
                .with("status", status)
                .with("body", body),
        }
    }

    /// Whether the code is what was refused, so the page asks for it again.
    #[must_use]
    pub fn about_the_code(&self) -> bool {
        matches!(self, Self::WrongCode { .. } | Self::TooManyTries { .. })
    }
}

/// The address a person typed, as a base URL: `http://` when no scheme was given, the library's
/// port (7372) when none was, and nothing after the host. Empty for an empty box.
#[must_use]
pub fn base_url(typed: &str) -> String {
    let typed = typed.trim();
    if typed.is_empty() {
        return String::new();
    }
    let (scheme, rest) = match typed.split_once("://") {
        Some((scheme, rest)) => (scheme.to_ascii_lowercase(), rest),
        None => ("http".to_owned(), typed),
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    // A port is what follows the last colon, unless that colon is inside an IPv6 address's
    // brackets.
    let has_port = host.rsplit_once(':').is_some_and(|(before, port)| {
        !port.is_empty() && !before.ends_with(':') && !port.contains(']')
    });
    if has_port {
        format!("{scheme}://{host}")
    } else {
        format!("{scheme}://{host}:{}", pm_api::library::DEFAULT_PORT)
    }
}

/// A client for the song library at one address.
#[derive(Debug, Clone)]
pub struct Client {
    http: reqwest::Client,
    base: String,
    code: String,
}

impl Client {
    /// A client for the library at `base`, such as `http://192.168.1.20:7372`, giving `code`.
    pub fn new(base: &str, code: &str) -> Self {
        Self {
            // Short, because a page waits on every one of these but the upload: a library that is
            // off should say so at once.
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(5))
                .build()
                .unwrap_or_default(),
            base: base.trim().trim_end_matches('/').to_owned(),
            code: code.trim().to_owned(),
        }
    }

    /// The base URL this client uses.
    pub fn base(&self) -> &str {
        &self.base
    }

    /// What answers at the address, which must be a song library.
    pub async fn discover(&self) -> Result<DiscoveryDto, LibraryError> {
        let response = self
            .http
            .get(format!("{}{DISCOVER}", self.base))
            .send()
            .await
            .map_err(|source| self.unreachable(source))?;
        let found: DiscoveryDto = match self.decode(response).await {
            Ok(found) => found,
            // An answer that is not a discovery is another program on the port.
            Err(LibraryError::Unexpected { .. } | LibraryError::Refused(_)) => {
                return Err(LibraryError::NotALibrary {
                    url: self.base.clone(),
                    app: String::new(),
                });
            }
            Err(other) => return Err(other),
        };
        if found.app != pm_api::discover::LIBRARY_APP {
            return Err(LibraryError::NotALibrary {
                url: self.base.clone(),
                app: found.app,
            });
        }
        Ok(found)
    }

    /// Whether the library takes the code: asks for its packages with it, which a library answers
    /// only to a code it knows (or to this computer).
    pub async fn check_code(&self) -> Result<(), LibraryError> {
        let response = self
            .coded(self.http.get(format!("{}{API_PATH}/packages", self.base)))
            .send()
            .await
            .map_err(|source| self.unreachable(source))?;
        self.decode::<serde_json::Value>(response).await.map(drop)
    }

    /// Sends the package `bytes`, named `name` (`book.pmpkg`), to the library; answers what the
    /// library says it did with it.
    pub async fn upload_package(&self, name: &str, bytes: Vec<u8>) -> Result<String, LibraryError> {
        let form = reqwest::multipart::Form::new().part(
            FILE_FIELD,
            reqwest::multipart::Part::bytes(bytes).file_name(name.to_owned()),
        );
        let response = self
            .coded(
                self.http
                    .post(format!("{}{API_PATH}/admin/packages/upload", self.base)),
            )
            .timeout(UPLOAD_TIMEOUT)
            .multipart(form)
            .send()
            .await
            .map_err(|source| self.unreachable(source))?;
        let report: ReportDto = self.decode(response).await?;
        Ok(report.report)
    }

    fn coded(&self, request: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        if self.code.is_empty() {
            request
        } else {
            request.header(pm_api::auth::HEADER, &self.code)
        }
    }

    fn unreachable(&self, source: reqwest::Error) -> LibraryError {
        LibraryError::Unreachable {
            url: self.base.clone(),
            source: source.without_url(),
        }
    }

    /// The body as `T` on a success; the library's refusal on a failure, the code's by its code.
    async fn decode<T: serde::de::DeserializeOwned>(
        &self,
        response: reqwest::Response,
    ) -> Result<T, LibraryError> {
        let status = response.status();
        let body = response
            .text()
            .await
            .map_err(|source| self.unreachable(source))?;
        if status.is_success() {
            return serde_json::from_str(&body).map_err(|_| LibraryError::Unexpected {
                status: status.as_u16(),
                body: shorten(&body),
            });
        }
        let url = self.base.clone();
        match serde_json::from_str::<ErrorDto>(&body) {
            Ok(error)
                if error.error == ApiError::CodeNeeded.code()
                    || error.error == ApiError::WrongCode.code() =>
            {
                Err(LibraryError::WrongCode { url })
            }
            Ok(error) if error.error == ApiError::TooManyTries.code() => {
                Err(LibraryError::TooManyTries { url })
            }
            Ok(error) if !error.message.is_empty() => Err(LibraryError::Refused(error.message)),
            _ => Err(LibraryError::Unexpected {
                status: status.as_u16(),
                body: shorten(&body),
            }),
        }
    }
}

/// A body short enough for a page.
fn shorten(body: &str) -> String {
    let body = body.trim();
    match body.char_indices().nth(200) {
        Some((at, _)) => format!("{}…", &body[..at]),
        None => body.to_owned(),
    }
}

/// Where the library chosen is now, from the libraries found on the network: the address of the
/// one with its id, when it is not where it answered last. As KaraokeMachine's Builder follows its
/// machine: by its id, never by its name, and never to another library.
#[must_use]
pub fn followed(
    chosen: &pm_curation::chosen::Chosen,
    found: &[pm_api::discover::Sighting],
) -> Option<String> {
    found
        .iter()
        .find(|seen| seen.id == chosen.id)
        .map(|seen| format!("http://{}:{}", seen.host, seen.port))
        .filter(|url| *url != chosen.url)
}

#[cfg(test)]
mod tests {
    use std::net::Ipv4Addr;

    use super::*;

    #[test]
    fn a_typed_address_gets_a_scheme_and_the_librarys_port() {
        assert_eq!(base_url(""), "");
        assert_eq!(base_url(" 192.168.1.20 "), "http://192.168.1.20:7372");
        assert_eq!(base_url("192.168.1.20:7500"), "http://192.168.1.20:7500");
        assert_eq!(
            base_url("http://study.local/admin/"),
            "http://study.local:7372"
        );
        assert_eq!(base_url("HTTP://study.local:80/x"), "http://study.local:80");
        assert_eq!(base_url("[fe80::1]"), "http://[fe80::1]:7372");
        assert_eq!(base_url("[fe80::1]:7500"), "http://[fe80::1]:7500");
    }

    #[test]
    fn the_library_is_followed_by_its_id_only() {
        let chosen = pm_curation::chosen::Chosen {
            url: "http://192.168.1.20:7372".to_owned(),
            id: "0123456789abcdef".to_owned(),
            name: "Study".to_owned(),
            code: String::new(),
        };
        let seen = |id: &str, host: [u8; 4], name: &str| pm_api::discover::Sighting {
            id: id.to_owned(),
            name: name.to_owned(),
            version: "1".to_owned(),
            host: Ipv4Addr::from(host),
            port: 7372,
            auth: false,
        };
        assert_eq!(followed(&chosen, &[]), None);
        assert_eq!(
            followed(
                &chosen,
                &[seen("fedcba9876543210", [192, 168, 1, 30], "Study")]
            ),
            None,
            "a library of the same name is another library"
        );
        assert_eq!(
            followed(
                &chosen,
                &[seen("0123456789abcdef", [192, 168, 1, 20], "Study")]
            ),
            None,
            "still where it was"
        );
        assert_eq!(
            followed(
                &chosen,
                &[
                    seen("fedcba9876543210", [192, 168, 1, 30], "Other"),
                    seen("0123456789abcdef", [192, 168, 1, 77], "Renamed"),
                ]
            )
            .as_deref(),
            Some("http://192.168.1.77:7372")
        );
    }
}
