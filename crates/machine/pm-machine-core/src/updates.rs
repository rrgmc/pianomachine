//! Telling the person a newer PianoMachine is out.
//!
//! Every release attaches an `update.json` (`tools/dist/update-manifest.sh`), and
//! personal-ai-shared's `update-check` reads it: whether its version is newer than this build's,
//! and which download suits this system. **Nothing is downloaded or installed by the app**: the
//! song list offers the download, or the release page, in the system's browser, and the person
//! installs it as they installed this one.
//!
//! [`Checker`] runs a look on a thread of its own, so a slow network never holds a frame. The
//! first automatic look comes a few seconds after the start, then every few hours while the app
//! runs; `update-check` itself reads the file at most once a day, and never when the person
//! turned automatic looks off (`updates.auto` in the settings). The Settings panel's Check now
//! looks at once, whatever the switch, and says what it found.
//!
//! What a look finds is an [`Offer`]: a list over the song list (Download, Skip this version,
//! Later) that waits for the song list to be on screen, so a song playing is never interrupted.
//! A failed automatic look is only logged. See `The app says when a newer release is out` in
//! `docs/decisions/distribution.md`.
//!
//! **A copy that Google Play or the App Store installed never looks**: the store updates it, and its
//! rules allow no other way. [`Checker::for_this_install`] makes the checker, or none there.

use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::{Duration, Instant, SystemTime};

use pm_display::ChoiceList;
use update_check::{CheckResult, Options, Outcome, State, Trigger, Update};

use crate::settings::{Settings, UpdateSettings};
use crate::words::{say, say_hint, say_with};

/// Where the releases are.
const OWNER: &str = "rrgmc";
const REPO: &str = "pianomachine";

/// Names another `update.json` for this run, to try a release before it exists: a `file://` URL
/// or a local server's.
pub const URL_ENV: &str = "PM_UPDATE_URL";

/// How long after the start the first automatic look waits, so it never slows the start.
pub const FIRST_DELAY: Duration = Duration::from_secs(5);

/// How often an automatic look is tried while the app runs; `update-check` reads the file at
/// most once a day of these.
pub const RECHECK: Duration = Duration::from_secs(6 * 60 * 60);

/// This build's version, as the release's tag names it without its `v`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Runs one look. The app's is [`update_check::check`]; tests pass a stand-in.
type Runner = Arc<dyn Fn(&Options, &State, Trigger) -> CheckResult + Send + Sync>;

/// What a finished look has for the app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Found {
    /// A newer release: offer it ([`crate::song_list::SongList::offer_update`]). `asked` when
    /// Check now found it, which the app answers even while a song is open.
    Update {
        /// The release.
        update: Update,
        /// Whether Check now asked.
        asked: bool,
    },
    /// What Check now found when it is not a newer release, for a notice.
    Notice(String),
}

/// Looks for a newer release: see the [module](self).
pub struct Checker {
    options: Options,
    run: Runner,
    /// The look running on its thread, and why it runs.
    job: Option<(Trigger, Receiver<CheckResult>)>,
    /// When the next automatic look is tried; `None` turns them off for this run.
    next_auto: Option<Instant>,
}

impl std::fmt::Debug for Checker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Checker")
            .field("url", &self.options.manifest_url)
            .field("running", &self.job.is_some())
            .field("next_auto", &self.next_auto)
            .finish_non_exhaustive()
    }
}

impl Checker {
    /// [`Checker::new`], or `None` for a copy that an app store installed and updates
    /// ([`crate::androidctx::installed_from_store`]): nothing looks then, by itself or asked.
    pub fn for_this_install(product: &str, now: Instant, from_store: bool) -> Option<Self> {
        if from_store {
            tracing::info!("a store installed this copy and updates it: no update check");
            return None;
        }
        Some(Self::new(product, now))
    }

    /// The checker of the program called `product` (`pianomachine`), as the
    /// request's User-Agent names it, started at `now`: its first automatic look waits
    /// [`FIRST_DELAY`]. [`URL_ENV`] names another file to read.
    pub fn new(product: &str, now: Instant) -> Self {
        let url = std::env::var(URL_ENV)
            .ok()
            .filter(|u| !u.is_empty())
            .unwrap_or_else(|| update_check::manifest_url(OWNER, REPO));
        Self::with_runner(
            Options::new(product, VERSION, url),
            Arc::new(update_check::check),
            now,
        )
    }

    fn with_runner(options: Options, run: Runner, now: Instant) -> Self {
        Self {
            options,
            run,
            job: None,
            next_auto: Some(now + FIRST_DELAY),
        }
    }

    /// Never looks on its own in this run, as for a screenshot: Check now still looks.
    pub fn no_automatic(&mut self) {
        self.next_auto = None;
    }

    /// This build's version.
    pub fn version(&self) -> &str {
        &self.options.current_version
    }

    /// Whether a look started with Check now is still running.
    pub fn checking(&self) -> bool {
        matches!(self.job, Some((Trigger::Manual, _)))
    }

    /// Looks now, unless a look is running (a Check now pressed during an automatic look waits
    /// for it, and is answered as a Check now). It ignores the day's wait, the switch and a
    /// skipped version.
    pub fn check_now(&mut self, settings: &Settings) {
        match &mut self.job {
            Some((trigger, _)) => *trigger = Trigger::Manual,
            None => self.start(settings, Trigger::Manual),
        }
    }

    fn start(&mut self, settings: &Settings, trigger: Trigger) {
        let (tx, rx) = channel();
        let (options, run, state) = (
            self.options.clone(),
            Arc::clone(&self.run),
            state_of(&settings.updates),
        );
        let spawned = std::thread::Builder::new()
            .name("updates".into())
            .spawn(move || {
                let _ = tx.send(run(&options, &state, trigger));
            });
        match spawned {
            Ok(_) => self.job = Some((trigger, rx)),
            Err(e) => tracing::warn!("cannot start the update check: {e}"),
        }
    }

    /// Call every time round the loop. Starts the automatic look when it is due, and takes a
    /// finished look's answer: what it read is kept in `settings` (written when it changed), a
    /// newer release is [`Found::Update`], and Check now's other answers a [`Found::Notice`]. An
    /// automatic look that found nothing, or failed, says nothing.
    pub fn poll(&mut self, now: Instant, settings: &mut Settings) -> Option<Found> {
        if self.job.is_none()
            && let Some(at) = self.next_auto
            && now >= at
        {
            self.next_auto = Some(now + RECHECK);
            if settings.updates.auto {
                self.start(settings, Trigger::Automatic);
            }
        }
        let (trigger, rx) = self.job.as_ref()?;
        let result = match rx.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => {
                self.job = None;
                return None;
            }
        };
        let trigger = *trigger;
        self.job = None;
        let kept = settings_of(&result.state, &settings.updates);
        if kept != settings.updates {
            settings.updates = kept;
            settings.save();
        }
        match result.outcome {
            Outcome::UpdateAvailable(update) => {
                tracing::info!(
                    version = update.version,
                    download = update.asset.as_ref().map(|a| a.key.as_str()),
                    "a newer release is out"
                );
                Some(Found::Update {
                    update,
                    asked: trigger == Trigger::Manual,
                })
            }
            Outcome::UpToDate if trigger == Trigger::Manual => Some(Found::Notice(say_with(
                "update-latest",
                &[("version", self.version().to_owned().into())],
            ))),
            Outcome::Failed(why) => {
                tracing::warn!("the update check failed: {why}");
                (trigger == Trigger::Manual).then(|| Found::Notice(say("update-failed")))
            }
            Outcome::UpToDate | Outcome::NotDue => None,
        }
    }
}

/// The settings' update state as `update-check` takes it.
fn state_of(kept: &UpdateSettings) -> State {
    State {
        enabled: kept.auto,
        last_check: kept
            .last_check
            .map(|secs| SystemTime::UNIX_EPOCH + Duration::from_secs(secs)),
        skipped_version: kept.skipped_version.clone(),
    }
}

/// `state`, as `update-check` gave it back, kept as the settings keep it. The switch stays as
/// `kept` has it: the person may have turned it while the look ran.
fn settings_of(state: &State, kept: &UpdateSettings) -> UpdateSettings {
    UpdateSettings {
        auto: kept.auto,
        last_check: state.last_check.and_then(|at| {
            at.duration_since(SystemTime::UNIX_EPOCH)
                .ok()
                .map(|d| d.as_secs())
        }),
        skipped_version: kept.skipped_version.clone(),
    }
}

/// What the person answers a newer release with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// Open this address in the browser: the download for this system, or the release page.
    Open(String),
    /// Say nothing more of this version, or of an older one, on an automatic look.
    Skip(String),
    /// Close it: the next automatic look tells again.
    Later,
}

/// A newer release offered over the song list, while it is open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offer {
    update: Update,
    /// This build's version, said in the title.
    current: String,
    /// The line the arrows are on.
    selected: usize,
}

/// The offer's lines, in order.
const LINES: usize = 3;

impl Offer {
    /// The offer of `update`, to a build of version `current`.
    pub fn new(update: Update, current: &str) -> Self {
        Self {
            update,
            current: current.to_owned(),
            selected: 0,
        }
    }

    /// The version offered.
    pub fn version(&self) -> &str {
        &self.update.version
    }

    /// Moves the selection by `delta` lines, stopping at the ends.
    pub fn move_by(&mut self, delta: isize) {
        self.selected = self.selected.saturating_add_signed(delta).min(LINES - 1);
    }

    /// The line the arrows are on.
    pub fn selected(&self) -> usize {
        self.selected
    }

    /// What line `line` answers.
    pub fn choice(&self, line: usize) -> Option<Answer> {
        match line {
            0 => Some(Answer::Open(self.address().to_owned())),
            1 => Some(Answer::Skip(self.update.version.clone())),
            2 => Some(Answer::Later),
            _ => None,
        }
    }

    /// What the first line opens: the download for this system when the release names one, else
    /// the release's page.
    fn address(&self) -> &str {
        self.update
            .asset
            .as_ref()
            .map_or(self.update.url.as_str(), |asset| asset.url.as_str())
    }

    /// The offer as the screen draws it.
    pub fn view(&self) -> ChoiceList {
        let open = if self.update.asset.is_some() {
            "update-download"
        } else {
            "update-open-page"
        };
        ChoiceList {
            title: say_with(
                "update-title",
                &[
                    ("version", self.update.version.clone().into()),
                    ("current", self.current.clone().into()),
                ],
            ),
            items: vec![say(open), say("update-skip"), say("update-later")],
            selected: self.selected,
            hint: say_hint("list-hint", "list-hint-touch"),
            ..ChoiceList::default()
        }
    }
}

/// Does what a look `found`: a newer release is offered on `songs`, the
/// song list, and the notice to say now is returned. Check now's find, made while a song is open
/// (`browsing` false), says where the offer waits; an automatic one says nothing until the song
/// list shows it.
pub fn take(
    found: Found,
    songs: &mut crate::song_list::SongList,
    browsing: bool,
) -> Option<String> {
    match found {
        Found::Update { update, asked } => {
            let notice = (asked && !browsing).then(|| {
                say_with(
                    "update-found-elsewhere",
                    &[("version", update.version.clone().into())],
                )
            });
            songs.offer_update(update, VERSION);
            notice
        }
        Found::Notice(text) => Some(text),
    }
}

/// What the Settings panel's Updates rows say under this build's version: whether Check now is
/// running.
pub fn status(checker: &Checker) -> String {
    let key = if checker.checking() {
        "update-version-checking"
    } else {
        "update-version"
    };
    say_with(key, &[("version", checker.version().to_owned().into())])
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use update_check::{Asset, Error};

    use super::*;

    fn update(version: &str, asset: bool) -> Update {
        Update {
            version: version.to_owned(),
            notes: String::new(),
            published: None,
            url: "https://example.com/release".to_owned(),
            asset: asset.then(|| Asset {
                key: "windows-x86_64".to_owned(),
                name: "setup.exe".to_owned(),
                url: "https://example.com/setup.exe".to_owned(),
                size: None,
                sha256: String::new(),
            }),
        }
    }

    /// A runner that answers `outcome`, reads at second 1000, and records what it was asked.
    fn runner(outcome: Outcome, seen: Arc<Mutex<Vec<(Trigger, bool)>>>) -> Runner {
        Arc::new(move |_, state, trigger| {
            seen.lock().unwrap().push((trigger, state.enabled));
            CheckResult {
                outcome: outcome.clone(),
                state: State {
                    last_check: Some(SystemTime::UNIX_EPOCH + Duration::from_secs(1000)),
                    ..state.clone()
                },
            }
        })
    }

    fn checker(outcome: Outcome, seen: &Arc<Mutex<Vec<(Trigger, bool)>>>, at: Instant) -> Checker {
        Checker::with_runner(
            Options::new("t", "1.0.0", "file:///none"),
            runner(outcome, Arc::clone(seen)),
            at,
        )
    }

    /// A checker whose looks do not finish until the test sends on the returned gate, one send per
    /// look: a look runs on its own thread, so without a gate it may be done before the next line
    /// of the test runs.
    fn gated_checker(
        outcome: Outcome,
        seen: &Arc<Mutex<Vec<(Trigger, bool)>>>,
        at: Instant,
    ) -> (Checker, std::sync::mpsc::Sender<()>) {
        let (open, gate) = channel::<()>();
        let gate = Mutex::new(gate);
        let answer = runner(outcome, Arc::clone(seen));
        let run: Runner = Arc::new(move |options, state, trigger| {
            let _ = gate.lock().unwrap().recv();
            answer(options, state, trigger)
        });
        let checker = Checker::with_runner(Options::new("t", "1.0.0", "file:///none"), run, at);
        (checker, open)
    }

    /// Settings kept nowhere, so a test writes no file.
    fn settings() -> Settings {
        Settings::default()
    }

    /// Polls at `now` until the look running is done; returns the last answer.
    fn settle(c: &mut Checker, now: Instant, settings: &mut Settings) -> Option<Found> {
        let start = Instant::now();
        loop {
            let found = c.poll(now, settings);
            if c.job.is_none() || start.elapsed() > Duration::from_secs(5) {
                return found;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn a_copy_from_a_store_has_no_checker() {
        let now = Instant::now();
        assert!(Checker::for_this_install("t", now, true).is_none());
        let checker = Checker::for_this_install("t", now, false).expect("a copy from GitHub looks");
        assert_eq!(checker.next_auto, Some(now + FIRST_DELAY));
    }

    #[test]
    fn the_first_automatic_look_waits_then_finds_the_update() {
        let start = Instant::now();
        let seen = Arc::default();
        let mut c = checker(
            Outcome::UpdateAvailable(update("1.1.0", false)),
            &seen,
            start,
        );
        let mut s = settings();
        assert_eq!(c.poll(start + Duration::from_secs(1), &mut s), None);
        assert!(c.job.is_none(), "nothing runs before the delay");
        let found = settle(&mut c, start + FIRST_DELAY, &mut s);
        assert_eq!(
            found,
            Some(Found::Update {
                update: update("1.1.0", false),
                asked: false
            })
        );
        assert_eq!(*seen.lock().unwrap(), vec![(Trigger::Automatic, true)]);
        assert_eq!(s.updates.last_check, Some(1000), "what was read is kept");
        // The next automatic look waits for RECHECK.
        assert_eq!(c.poll(start + FIRST_DELAY * 2, &mut s), None);
        assert!(c.job.is_none());
        // Waited for rather than caught running: the look is a thread that may finish before the
        // poll that started it asks for its answer.
        assert!(
            matches!(
                settle(&mut c, start + FIRST_DELAY + RECHECK, &mut s),
                Some(Found::Update { asked: false, .. })
            ),
            "and then looks again"
        );
        assert_eq!(seen.lock().unwrap().len(), 2);
    }

    #[test]
    fn the_switch_off_keeps_automatic_looks_from_running() {
        let start = Instant::now();
        let seen = Arc::default();
        let mut c = checker(Outcome::UpToDate, &seen, start);
        let mut s = settings();
        s.updates.auto = false;
        assert_eq!(c.poll(start + FIRST_DELAY, &mut s), None);
        assert!(c.job.is_none());
        assert!(seen.lock().unwrap().is_empty());
    }

    #[test]
    fn no_automatic_leaves_only_check_now() {
        let start = Instant::now();
        let seen = Arc::default();
        let mut c = checker(Outcome::UpToDate, &seen, start);
        c.no_automatic();
        let mut s = settings();
        assert_eq!(c.poll(start + RECHECK * 2, &mut s), None);
        assert!(seen.lock().unwrap().is_empty());
        c.check_now(&s);
        assert!(c.checking());
        assert!(matches!(
            settle(&mut c, start, &mut s),
            Some(Found::Notice(_))
        ));
    }

    #[test]
    fn check_now_tells_what_it_found_and_an_automatic_look_does_not() {
        let start = Instant::now();
        let mut s = settings();
        for outcome in [
            Outcome::UpToDate,
            Outcome::Failed(Error::Fetch("offline".into())),
        ] {
            let seen = Arc::default();
            let mut c = checker(outcome.clone(), &seen, start);
            c.check_now(&s);
            let found = settle(&mut c, start, &mut s);
            assert!(matches!(found, Some(Found::Notice(_))), "{outcome:?}");
            assert_eq!(seen.lock().unwrap()[0].0, Trigger::Manual);

            let mut c = checker(outcome.clone(), &seen, start);
            assert_eq!(settle(&mut c, start + FIRST_DELAY, &mut s), None);
        }
    }

    #[test]
    fn check_now_during_an_automatic_look_is_answered_as_check_now() {
        let start = Instant::now();
        let seen = Arc::default();
        // Gated, so the automatic look is still running when Check now is pressed.
        let (mut c, open) = gated_checker(Outcome::UpToDate, &seen, start);
        let mut s = settings();
        assert_eq!(c.poll(start + FIRST_DELAY, &mut s), None);
        c.check_now(&s);
        assert!(c.checking());
        open.send(()).unwrap();
        assert!(matches!(
            settle(&mut c, start + FIRST_DELAY, &mut s),
            Some(Found::Notice(_))
        ));
        assert_eq!(seen.lock().unwrap().len(), 1, "one look, not two");
    }

    #[test]
    fn the_state_round_trips_and_keeps_the_switch_and_the_skip() {
        let kept = UpdateSettings {
            auto: false,
            last_check: Some(42),
            skipped_version: Some("1.2.0".into()),
        };
        let state = state_of(&kept);
        assert!(!state.enabled);
        assert_eq!(state.skipped_version.as_deref(), Some("1.2.0"));
        assert_eq!(settings_of(&state, &kept), kept);
        let read = State {
            last_check: Some(SystemTime::UNIX_EPOCH + Duration::from_secs(99)),
            enabled: true,
            skipped_version: None,
        };
        assert_eq!(
            settings_of(&read, &kept),
            UpdateSettings {
                last_check: Some(99),
                ..kept
            }
        );
    }

    #[test]
    fn the_offer_opens_the_download_or_the_page_and_skips_its_version() {
        let offer = Offer::new(update("1.1.0", true), "1.0.0");
        assert_eq!(
            offer.choice(0),
            Some(Answer::Open("https://example.com/setup.exe".into()))
        );
        assert_eq!(offer.choice(1), Some(Answer::Skip("1.1.0".into())));
        assert_eq!(offer.choice(2), Some(Answer::Later));
        assert_eq!(offer.choice(3), None);
        let page = Offer::new(update("1.1.0", false), "1.0.0");
        assert_eq!(
            page.choice(0),
            Some(Answer::Open("https://example.com/release".into()))
        );
        let view = offer.view();
        assert_eq!(view.items.len(), LINES);
        assert!(view.title.contains("1.1.0") && view.title.contains("1.0.0"));
        assert_ne!(view.items[0], page.view().items[0]);
    }

    #[test]
    fn the_offer_selection_stops_at_its_ends() {
        let mut offer = Offer::new(update("1.1.0", false), "1.0.0");
        offer.move_by(-1);
        assert_eq!(offer.selected(), 0);
        offer.move_by(10);
        assert_eq!(offer.selected(), LINES - 1);
    }
}
