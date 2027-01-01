//! The machine under PianoMachine's screen.
//!
//! The app (`pianomachine`) has its screens and loop; under them is the machine, here:
//!
//! - **The settings** ([`settings`]): `settings.json`, what the player chose between runs; and
//!   [`song_lists`], Recent and the favorites folders.
//! - **The folders** ([`folders`]): the data folder, its packages and banks, the loose songs.
//! - **The bank** ([`bank`], [`fetch`]): reading a SoundFont, the bundled one when there is none,
//!   and downloading the recommended Colombo.
//! - **The sound** ([`audio`], [`practice`], [`clock`], [`wait`]): the device lost and found
//!   again, the practice aids as orders to the player, the song's time for the screen, and the
//!   notes wait mode waits for.
//! - **MIDI** (`midi`, with the `midi` feature): the ports, thru and what the keys hold.
//! - **Opening songs** ([`opened`], [`pick`], [`song_folder`], [`prepared`]): packages added from
//!   outside, a file picked and scored, the folders of loose MIDI and KAR files, and a song read
//!   and grouped into parts, ready to play.
//! - **The song list's state** ([`browser`], [`favorites_menu`], [`backup`], [`song_language`]):
//!   Recent, Favorites and their folders, and the songs' languages; and [`song_list`], the song
//!   list itself: what a click, a key or a dialog's answer does there.
//! - **The words** ([`words`], [`language`]): the catalogs, the language spoken and its list.
//! - **A newer release** ([`updates`]): looking for one, and offering it over the song list.
//! - **The API's card** ([`api_card`]): the page's address, its QR code and the code, to reach the
//!   app from the home network.
//! - **Another app's remote** ([`remote`]): its song screen drawn from what its API says, each
//!   press one of its routes, with no notes.
//! - **The window and the device** ([`window`], [`form`], [`touch`], [`pacing`], [`ioscfg`],
//!   [`androidctx`], [`androidassets`], [`phone`], [`tv`]): the window opened and remembered, its
//!   size and touch sizes chosen at run time, touch gestures, when to draw, the iOS container's
//!   folders, Android's context for cpal and midir and the APK's bundled font, the run on a device,
//!   and whether that device is a television.
//!
//! Nothing here draws a screen of its own but the song list, through `pm-display`'s pictures; the
//! other screens, and which screen shows when, are the app's.

pub mod androidassets;
pub mod androidctx;
pub mod api_card;
pub mod args;
pub mod audio;
pub use sm_android::audiofocus;
pub mod backup;
pub mod bank;
pub mod browser;
pub mod camera;
pub mod clock;
mod codes;
pub mod compact;
pub mod device_name;
pub mod favorites_menu;
pub mod fetch;
pub mod folders;
pub mod form;
pub mod ioscfg;
pub mod lanes;
pub mod language;
pub mod library;
pub mod library_list;
#[cfg(feature = "midi")]
pub mod midi;
pub mod opened;
pub mod pacing;
pub mod phone;
pub mod pick;
pub mod practice;
pub mod prepared;
pub mod remote;
pub mod samples;
pub mod scan;
pub mod settings;
pub mod share;
pub mod song_filter;
pub mod song_folder;
pub mod song_language;
pub mod song_list;
pub mod song_lists;
pub mod touch;
pub mod tv;
pub mod typing;
pub mod updates;
pub mod wait;
pub mod window;
pub mod words;

/// Sends the log to standard error, once: the desktop's `main` calls it, and so may the iOS shell
/// before a device run (`pm_machine_configure`); a second subscriber would be a panic. Xcode's
/// console shows an iOS app's standard error. On Android it is [`install_logging_as`] with the full
/// app's tag.
pub fn install_logging() {
    install_logging_as(c"pianomachine");
}

/// [`install_logging`], with the tag the lines carry in Android's log, `pianomachine`, so
/// `adb logcat -s pianomachine` shows the app alone. Android points
/// standard error at nothing, so there the log goes to logcat (`sm-androidlog`), and with it the
/// panic logger [`phone::run_on_phone`] installs; elsewhere the tag is unused.
pub fn install_logging_as(tag: &'static std::ffi::CStr) {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let filter =
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into());
        logging::init(filter, tag);
    });
}

// Where the log goes: logcat on Android (`logging/android.rs`), standard error everywhere else
// (`logging/other.rs`).
#[cfg(target_os = "android")]
#[path = "logging/android.rs"]
mod logging;
#[cfg(not(target_os = "android"))]
#[path = "logging/other.rs"]
mod logging;
