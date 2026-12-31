//! A device on a song library: choosing one, keeping a copy of its packages, and leaving it.
//!
//! **The copy is a package folder like any other** (`docs/decisions/library.md`): the library's
//! packages are copied whole, with `sm-mirror`, into `library/<library id>/packages` in the data
//! folder, and the song list reads that folder after the device's own ([`pm_pkg::Catalog::scan_beside`]).
//! Its read token is in `library/tokens/<library id>`, which Android's backup leaves out. Nothing else
//! of the library is written, and leaving it deletes both.
//!
//! **On a thread of its own** ([`Link`]): a copy at the start, when the library is chosen, and
//! every [`SYNC_EVERY`]; the song list asks once a frame whether something arrived or went.
//! A library that does not answer leaves the copy as it was, and is looked for by its id on the
//! home network, in case it moved to another address.
//!
//! **Choosing asks first** ([`choose`]): the address must answer as a song library, as the id it
//! was found under when it was found, and with its read password when it has one, which is spent
//! for a token at once and kept nowhere. Only then is anything written.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use pm_api::discover::{LIBRARY_APP, LIBRARY_SERVICE};
use pm_api::dto::DiscoveryDto;
use pm_api::library::{DEFAULT_PORT, LOGIN_PATH, MANIFEST_PATH, PasswordRequest, ReadToken};
use serde::{Deserialize, Serialize};

/// How often a copy is brought up to date while the app runs.
pub const SYNC_EVERY: Duration = Duration::from_secs(5 * 60);

/// How long a question to a library waits for its answer.
const ASK_TIMEOUT: Duration = Duration::from_secs(5);

/// How long a library that stopped answering is looked for on the network, by its id.
const LOOK_FOR: Duration = Duration::from_secs(4);

/// The library a device uses, as its settings keep it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LibraryChoice {
    /// Its id, which the device anchors on: a library found at another address is followed, a
    /// different one at the old address never taken.
    pub id: String,
    /// What it calls itself.
    pub name: String,
    /// Where it was last found: `http://host:port`.
    pub address: String,
}

/// Why a library was not chosen, or a copy not made.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Refusal {
    /// What was typed is not an address.
    #[error("{0} is not an address")]
    NotAnAddress(String),
    /// Nothing answered there.
    #[error("the song library at {0} is not answering")]
    Unreachable(String),
    /// Something answered, and it is not a song library.
    #[error("{0} is not a song library")]
    NotALibrary(String),
    /// A song library answered, and not the one found under that id.
    #[error("another song library answers at {0}")]
    NotTheOne(String),
    /// It wants its read password.
    #[error("the song library wants its read password")]
    PasswordNeeded,
    /// The password given is not its read password.
    #[error("that is not the song library's read password")]
    WrongPassword,
    /// Too many wrong passwords lately.
    #[error("too many wrong passwords: wait a minute and try again")]
    TooManyTries,
    /// Anything else, in its own words.
    #[error("{0}")]
    Failed(String),
}

impl Refusal {
    /// The refusal in the app's words, for a person to read on a page.
    #[must_use]
    pub fn said(&self) -> String {
        use crate::words::{say, say_with};
        let at = |id: &str, address: &str| say_with(id, &[("address", address.into())]);
        match self {
            Self::NotAnAddress(address) => at("library-not-an-address", address),
            Self::Unreachable(address) => at("library-unreachable", address),
            Self::NotALibrary(address) => at("library-not-a-library", address),
            Self::NotTheOne(address) => at("library-not-the-one", address),
            Self::PasswordNeeded => say("library-password-needed"),
            Self::WrongPassword => say("library-wrong-password"),
            Self::TooManyTries => say("library-too-many-tries"),
            Self::Failed(error) => say_with("library-failed", &[("error", error.as_str().into())]),
        }
    }

    /// Whether a password would answer it: the page then asks for one.
    #[must_use]
    pub fn wants_password(&self) -> bool {
        matches!(
            self,
            Self::PasswordNeeded | Self::WrongPassword | Self::TooManyTries
        )
    }
}

/// The data folder's `library` folder, which holds every library's folder.
#[must_use]
pub fn root() -> Option<PathBuf> {
    crate::folders::data_dir().map(|dir| dir.join("library"))
}

/// Library `id`'s folder below `root`.
#[must_use]
pub fn dir(root: &Path, id: &str) -> PathBuf {
    root.join(id)
}

/// Library `id`'s copy of its packages, below `root`: a package folder the song list reads.
#[must_use]
pub fn copy_dir(root: &Path, id: &str) -> PathBuf {
    dir(root, id).join("packages")
}

/// The folder of every library's read token, below `root`: apart from the copies, so that Android's
/// backup leaves it out by its name (`res/xml` of the Android app). No library's id is this word.
const TOKENS: &str = "tokens";

/// Where library `id`'s read token is kept, below `root`.
#[must_use]
pub fn token_file(root: &Path, id: &str) -> PathBuf {
    root.join(TOKENS).join(id)
}

/// Moves library `id`'s token out of the library's own folder, where older builds kept it.
fn move_token(root: &Path, id: &str) {
    let (old, new) = (dir(root, id).join("token"), token_file(root, id));
    if !old.is_file() {
        return;
    }
    let moved =
        std::fs::create_dir_all(root.join(TOKENS)).and_then(|()| std::fs::rename(&old, new));
    if let Err(e) = moved {
        tracing::warn!(%id, "the song library's token was not moved: {e}");
    }
}

/// The token kept for library `id`, if one is.
#[must_use]
pub fn token(root: &Path, id: &str) -> Option<String> {
    std::fs::read_to_string(token_file(root, id))
        .ok()
        .map(|t| t.trim().to_owned())
        .filter(|t| !t.is_empty())
}

/// `http://host:port` for an address typed (`192.168.1.5`, `192.168.1.5:7372`, a page's URL);
/// the library's port when none is given.
#[must_use]
pub fn base_url(typed: &str) -> Option<String> {
    let (host, port) = crate::remote::connect::parse_address_or(typed, DEFAULT_PORT)?;
    Some(if host.contains(':') {
        format!("http://[{host}]:{port}")
    } else {
        format!("http://{host}:{port}")
    })
}

fn http() -> reqwest::blocking::Client {
    reqwest::blocking::Client::builder()
        .timeout(ASK_TIMEOUT)
        .connect_timeout(ASK_TIMEOUT)
        .build()
        .unwrap_or_default()
}

/// What answers at `base`, when it is a song library.
fn discover(client: &reqwest::blocking::Client, base: &str) -> Result<DiscoveryDto, Refusal> {
    let url = format!("{base}{}/discover", pm_api::connect::API_PATH);
    let answer = client
        .get(&url)
        .send()
        .map_err(|_| Refusal::Unreachable(base.to_owned()))?;
    if !answer.status().is_success() {
        return Err(Refusal::NotALibrary(base.to_owned()));
    }
    let found: DiscoveryDto = answer
        .json()
        .map_err(|_| Refusal::NotALibrary(base.to_owned()))?;
    if found.app != LIBRARY_APP || !pm_api::discover::is_id(&found.id) {
        return Err(Refusal::NotALibrary(base.to_owned()));
    }
    Ok(found)
}

/// Chooses the library at `address` (typed, or found as `expect`), spending `password` for a
/// token when one is given, and keeping the token below `root`. Writes nothing for one that
/// refuses. Waits on the network, a few seconds at most.
///
/// # Errors
///
/// Why it was not chosen.
pub fn choose(
    root: &Path,
    address: &str,
    expect: Option<&str>,
    password: Option<&str>,
) -> Result<LibraryChoice, Refusal> {
    let base = base_url(address).ok_or_else(|| Refusal::NotAnAddress(address.to_owned()))?;
    let client = http();
    let found = discover(&client, &base)?;
    if expect.is_some_and(|id| id != found.id) {
        return Err(Refusal::NotTheOne(base));
    }
    let password = password.map(str::trim).filter(|p| !p.is_empty());
    if let Some(password) = password {
        let answer = client
            .post(format!("{base}{LOGIN_PATH}"))
            .json(&PasswordRequest {
                password: password.to_owned(),
            })
            .send()
            .map_err(|_| Refusal::Unreachable(base.clone()))?;
        match answer.status().as_u16() {
            200 => {
                let ReadToken { token } = answer.json().map_err(|e| {
                    Refusal::Failed(format!("the library's token does not read: {e}"))
                })?;
                let file = token_file(root, &found.id);
                write_token(&file, &token)
                    .map_err(|e| Refusal::Failed(format!("the token cannot be kept: {e}")))?;
            }
            401 => return Err(Refusal::WrongPassword),
            429 => return Err(Refusal::TooManyTries),
            // A library with no read password: nothing to spend it on.
            422 => {}
            status => {
                return Err(Refusal::Failed(format!(
                    "the song library answered {status}"
                )));
            }
        }
    } else if found.auth == Some(true) {
        // A token kept from before may still open it.
        let mut asked = client.get(format!("{base}{MANIFEST_PATH}"));
        if let Some(token) = token(root, &found.id) {
            asked = asked.bearer_auth(token);
        }
        let answer = asked
            .send()
            .map_err(|_| Refusal::Unreachable(base.clone()))?;
        if answer.status().as_u16() == 401 {
            return Err(Refusal::PasswordNeeded);
        }
    }
    tracing::info!(id = %found.id, %base, "a song library chosen");
    Ok(LibraryChoice {
        id: found.id,
        name: found.name,
        address: base,
    })
}

fn write_token(file: &Path, token: &str) -> std::io::Result<()> {
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(file, token)
}

/// Deletes library `id`'s folder below `root`: its copy and its token.
pub fn forget(root: &Path, id: &str) {
    if !pm_api::discover::is_id(id) {
        return;
    }
    if let Err(e) = std::fs::remove_file(token_file(root, id))
        && e.kind() != std::io::ErrorKind::NotFound
    {
        tracing::warn!(%id, "a song library's token not deleted: {e}");
    }
    match std::fs::remove_dir_all(dir(root, id)) {
        Ok(()) => tracing::info!(%id, "a song library's copy deleted"),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => tracing::warn!(%id, "a song library's copy not deleted: {e}"),
    }
}

/// The song libraries on the home network: mDNS and a sweep of the libraries' port, for `look`.
#[must_use]
pub fn find(look: Duration) -> Vec<LibraryChoice> {
    let mut finder = pm_api::discover::Finder::start_for(&LIBRARY_SERVICE, "", DEFAULT_PORT);
    let until = Instant::now() + look;
    while Instant::now() < until {
        finder.poll();
        std::thread::sleep(Duration::from_millis(100));
    }
    finder.poll();
    finder
        .found()
        .into_iter()
        .map(|seen| LibraryChoice {
            id: seen.id,
            name: seen.name,
            address: format!("http://{}:{}", seen.host, seen.port),
        })
        .collect()
}

/// How a copy stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Following {
    /// The first copy is under way.
    Copying,
    /// The copy is as the library's packages were at the last look.
    Ready,
    /// The library did not answer at the last look; the copy is kept.
    Unreachable,
    /// The library wants its read password again (it was changed); the copy is kept.
    PasswordNeeded,
    /// The copy could not be made, and why.
    Failed(String),
}

impl Following {
    /// Its name on the API (`pm_api::library::SongLibraryDto::state`).
    #[must_use]
    pub fn name(&self) -> &'static str {
        match self {
            Self::Copying => "copying",
            Self::Ready => "ready",
            Self::Unreachable => "unreachable",
            Self::PasswordNeeded => "password",
            Self::Failed(_) => "failed",
        }
    }
}

/// What a [`Link`] has to tell the song list since it last asked.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct News {
    /// A package arrived, was replaced or went: the song list is read again.
    pub changed: bool,
    /// The library was found at another address, which the settings keep.
    pub moved_to: Option<String>,
}

#[derive(Debug)]
struct Shared {
    following: Following,
    news: News,
    address: String,
}

/// A library followed: its copy kept up to date on a thread of its own, until dropped.
#[derive(Debug)]
pub struct Link {
    choice: LibraryChoice,
    shared: Arc<Mutex<Shared>>,
    wake: mpsc::Sender<()>,
    stop: Arc<AtomicBool>,
}

impl Link {
    /// Follows `choice`, its copy and token below `root`: a copy now, and every [`SYNC_EVERY`].
    #[must_use]
    pub fn start(root: &Path, choice: LibraryChoice) -> Self {
        move_token(root, &choice.id);
        let shared = Arc::new(Mutex::new(Shared {
            following: Following::Copying,
            news: News::default(),
            address: choice.address.clone(),
        }));
        let (wake, woken) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let (root, id) = (root.to_path_buf(), choice.id.clone());
        let (thread_shared, thread_stop) = (Arc::clone(&shared), Arc::clone(&stop));
        let spawned = std::thread::Builder::new()
            .name("pm-library".into())
            .spawn(move || follow(&root, &id, &thread_shared, &thread_stop, &woken));
        if let Err(e) = spawned {
            tracing::warn!("the song library is not followed: {e}");
            lock(&shared).following = Following::Failed(e.to_string());
        }
        Self {
            choice,
            shared,
            wake,
            stop,
        }
    }

    /// The library followed.
    #[must_use]
    pub fn choice(&self) -> &LibraryChoice {
        &self.choice
    }

    /// How its copy stands.
    #[must_use]
    pub fn following(&self) -> Following {
        lock(&self.shared).following.clone()
    }

    /// What happened since the last call.
    pub fn take_news(&mut self) -> News {
        let news = std::mem::take(&mut lock(&self.shared).news);
        if let Some(address) = &news.moved_to {
            self.choice.address.clone_from(address);
        }
        news
    }

    /// Brings the copy up to date now, rather than at the next look.
    pub fn sync_now(&self) {
        let _ = self.wake.send(());
    }
}

impl Drop for Link {
    fn drop(&mut self) {
        // Not waited for: a copy under way ends at its next file, and touches nothing after.
        self.stop.store(true, Ordering::Relaxed);
        let _ = self.wake.send(());
    }
}

fn lock(shared: &Mutex<Shared>) -> std::sync::MutexGuard<'_, Shared> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The thread: a copy, then a wait for the next look or a wake, until told to stop.
fn follow(
    root: &Path,
    id: &str,
    shared: &Mutex<Shared>,
    stop: &AtomicBool,
    woken: &mpsc::Receiver<()>,
) {
    let dest = copy_dir(root, id);
    loop {
        if stop.load(Ordering::Relaxed) {
            return;
        }
        let address = lock(shared).address.clone();
        let mut now = copy_once(root, id, &address, &dest);
        if now == Err(Following::Unreachable)
            && let Some(moved) = look_for(id)
            && moved != address
        {
            tracing::info!(%id, %moved, "the song library moved");
            lock(shared).address.clone_from(&moved);
            lock(shared).news.moved_to = Some(moved.clone());
            now = copy_once(root, id, &moved, &dest);
        }
        if stop.load(Ordering::Relaxed) {
            return;
        }
        {
            let mut shared = lock(shared);
            match now {
                Ok(changed) => {
                    shared.following = Following::Ready;
                    shared.news.changed |= changed;
                }
                Err(following) => shared.following = following,
            }
        }
        match woken.recv_timeout(SYNC_EVERY) {
            Ok(()) | Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

/// One copy of library `id` at `address` into `dest`: whether anything changed, else how it
/// stands.
fn copy_once(root: &Path, id: &str, address: &str, dest: &Path) -> Result<bool, Following> {
    let mut options = sm_mirror::Options::default();
    if let Some(token) = token(root, id) {
        options
            .headers
            .push(("Authorization".to_owned(), format!("Bearer {token}")));
    }
    let manifest = format!("{address}{MANIFEST_PATH}");
    match sm_mirror::Mirror::with_options(options).sync(&manifest, dest) {
        Ok(report) => {
            let changed = !report.is_unchanged();
            if changed {
                tracing::info!(
                    %id,
                    added = report.added.len(),
                    replaced = report.replaced.len(),
                    removed = report.removed.len(),
                    "the song library's copy changed"
                );
            }
            Ok(changed)
        }
        Err(e) if e.is_unreachable() => {
            tracing::info!(%id, "the song library is not answering: {e}");
            Err(Following::Unreachable)
        }
        Err(sm_mirror::Error::Status { status: 401, .. }) => {
            tracing::info!(%id, "the song library wants its read password");
            Err(Following::PasswordNeeded)
        }
        Err(e) => {
            tracing::warn!(%id, "the song library's copy failed: {e}");
            Err(Following::Failed(e.to_string()))
        }
    }
}

/// Where library `id` answers now, if it is on the network at all.
fn look_for(id: &str) -> Option<String> {
    find(LOOK_FOR)
        .into_iter()
        .find(|found| found.id == id)
        .map(|found| found.address)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_typed_takes_the_librarys_port_unless_it_names_one() {
        assert_eq!(
            base_url("192.168.1.5").as_deref(),
            Some("http://192.168.1.5:7372")
        );
        assert_eq!(
            base_url(" http://192.168.1.5:7672/admin/ ").as_deref(),
            Some("http://192.168.1.5:7672")
        );
        assert_eq!(base_url("").as_deref(), None);
    }

    #[test]
    fn a_token_moves_to_the_tokens_folder_and_goes_with_its_library() {
        let root = std::env::temp_dir().join(format!("pm-library-token-{}", std::process::id()));
        let id = "0123456789abcdef";
        std::fs::create_dir_all(copy_dir(&root, id)).unwrap();
        let old = dir(&root, id).join("token");
        std::fs::write(&old, "a token\n").unwrap();
        move_token(&root, id);
        assert!(!old.exists());
        assert_eq!(token(&root, id).as_deref(), Some("a token"));
        move_token(&root, id);
        assert_eq!(token(&root, id).as_deref(), Some("a token"), "moved once");
        forget(&root, id);
        assert_eq!(token(&root, id), None);
        assert!(!dir(&root, id).exists());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn nothing_is_deleted_for_an_id_that_is_not_one() {
        let root = std::env::temp_dir().join(format!("pm-library-forget-{}", std::process::id()));
        std::fs::create_dir_all(root.join("keep")).unwrap();
        forget(&root, "..");
        forget(&root, "keep");
        assert!(root.join("keep").is_dir());
        std::fs::remove_dir_all(&root).unwrap();
    }
}
