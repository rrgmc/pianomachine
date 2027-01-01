# PianoMachine for Android

The Gradle project of the Android app. How it is built is in
[`BUILDING.md`](../../../BUILDING.md), and how it works in
[`docs/architecture/android.md`](../../../docs/architecture/android.md). This page holds what its
Google Play listing needs. Nothing here uploads to Google: the owner does that in Play Console.

## Google Play

Google Play takes an Android App Bundle (`.aab`), not an APK. `apk.sh --bundle` writes
`dist/apk/android/pianomachine-<version>-android.aab`, with the libraries, the version and the key of
the release APK. The release workflow attaches it to each GitHub release beside the APK.

### The signing key

Google signs every app that Play installs, with a key that Google keeps (Play App Signing). When you
create the app in Play Console, choose to **use an existing key**, and upload the release key with the
tool that Play Console offers. Copies from Play and from GitHub then have the same signature and can
update each other. If Google makes a new key instead, a person who changes from one source to the
other has to uninstall the app first, which deletes their songs and settings. The choice cannot be
undone after the first release.

### Check a bundle before you upload it

[bundletool](https://github.com/google/bundletool/releases) makes the APKs that Play would make for a
connected device, and installs them. Uninstall a release copy first, since bundletool signs with the
debug key.

```sh
java -jar bundletool-all.jar build-apks --bundle pianomachine-<version>-android.aab \
    --output app.apks --connected-device
java -jar bundletool-all.jar install-apks --apks app.apks
```

`stage.sh` stops the build when a 64-bit library is not aligned to 16 KB memory pages, which Play
requires. Play allows 500 MB of compressed download for the base module. The app is far below that,
so it needs no asset delivery.

### The listing

| Play Console field | File |
|---|---|
| App name, 30 characters at most | `play/<language>/title.txt` |
| Short description, 80 at most | `play/<language>/short-description.txt` |
| Full description, 4,000 at most | `play/<language>/full-description.txt` |
| App icon, 512 × 512 | `play/icon-512.png` |
| Feature graphic, 1024 × 500 | `play/feature-graphic.png` |
| Phone screenshots | `play/screenshots/*.png` |

The languages are `en-US` and `pt-BR`. `task icon` draws the icon and the feature graphic. The
screenshots are of the app on an emulator, with the public-domain songs of `tools/dev/screenshots`.

### The forms

These are the answers saved in Play Console. Each follows from what the app does.

| Form | Answer | Why |
|---|---|---|
| Privacy policy | <https://github.com/rrgmc/pianomachine/blob/master/docs/PRIVACY.md> | English and Brazilian Portuguese |
| Sign in details (app access) | Yes, some functions are restricted, with the instructions below | There is no account. But the app comes without songs, and a phone needs a code to control it, so the reviewer needs instructions. Sharing them with Google's partner devices is off |
| Ads | No ads | No advertising library in the app |
| Content rating | Category "All other app types". Yes to online content. No to violence, sex, language, drugs, age-restricted products and cash rewards. No to users interacting or exchanging content, to sharing the location and to selling anything | The app can download the optional sound bank, which counts as online content. Otherwise it plays files that the person brings. The result is the lowest rating, such as PEGI 3 |
| Target audience | 13 and over (13-15, 16-17, 18 and over), not directed at children | An app for younger age groups must also meet Play's Families policy |
| Data safety | No data collected and no data shared | See below |
| Government, financial and health apps | None of these | |
| Foreground service types | None: the form does not appear | The app declares no service. It pauses when you leave it |
| Advertising ID | Not used | No permission `AD_ID` in the manifest |
| Category | Music & Audio | |
| Contact email | Set in Play Console | Google Play shows it to everybody |
| Pictures made with AI | The icon and the feature graphic have Google's label | The screenshots show the real app, so they have none |

**The instructions for the reviewer.** The form takes 500 characters at most:

```
No account or payment. The app has no songs of its own. Public-domain sample: https://github.com/rrgmc/pianomachine/raw/master/tools/dev/screenshots/songs/ode.mid Download it, then open it from Downloads with PianoMachine. Optional, off by default: Settings > General > Playing from outside > Home network. From a phone then shows an address and a 6-digit code. Open the address in a browser on the same Wi-Fi and type the code. Each device makes its own code, so there is no fixed one.
```

Keep the sample song at that address, or change the form too.

**Data safety.** Play counts data as collected when it leaves the device for the developer or another
company. The app has no server of its own and no analytics or crash library. It asks GitHub for the
sound bank, only after the person agrees, which carries nothing about the person. Songs, favorites and codes go only between the
person's own devices, on their network, when they turn that on. That connection is not encrypted, so
do not answer that data is encrypted in transit if the form asks. Google asks no deletion method of an
app without accounts.

**Android's backup.** Android may copy the app's data to the person's own Google account, which is not
a collection by the app. The backup leaves out the codes of the home network
and the downloaded sound bank (`res/xml/data_extraction_rules.xml`). Android backs up 25 MB of an app
at most, and nothing of one that has more, such as large song packages.

**What the app does with the person's content.** It reads the MIDI, KAR and package files that the
person chooses. It copies them into its own folder and sends them nowhere. It does not check who owns
the rights to a file. It has no song shop, search or links to songs.

### Permissions

| Permission | Why | What Play asks |
|---|---|---|
| `INTERNET` | The sound bank, and the functions on the home network | Nothing |
| `CHANGE_WIFI_MULTICAST_STATE` | Find other devices with PianoMachine on the home network, and be found | Nothing |
| `BLUETOOTH_SCAN` | Find a Bluetooth MIDI keyboard, on Android 12 and later. It has `neverForLocation`: Android then gives the app no result that tells where the device is, and asks for no location permission | Nothing |
| `BLUETOOTH_CONNECT` | Connect to that keyboard, on Android 12 and later | Nothing |
| `BLUETOOTH`, `BLUETOOTH_ADMIN` | The same, with `maxSdkVersion="30"`: Android 11 and earlier only | Nothing |
| `ACCESS_FINE_LOCATION` | Android 11 and earlier give no Bluetooth scan result without it. `maxSdkVersion="30"`: later versions never see it. The app never reads the location | Data safety: location is not collected. The declaration form for location is for access in the background, which the app does not have |

The app asks for the Bluetooth and location permissions only when the person taps the Bluetooth MIDI
row in Settings.

### Updates

Play does not allow an app that it installed to update itself in another way. A copy that Google Play
installed does not look for a newer release and has no Updates in its settings. Its About section
opens the privacy policy: Play asks for that link inside the app too
([the decision](../../../docs/decisions/distribution.md)).

### Licenses of what the app carries

The app shows the full texts: **Settings > About > Licenses**, or **About** in a phone's menu.
`task licenses` collects them, and CI checks that they are up to date.

| Work | License | On Google Play |
|---|---|---|
| [GeneralUser GS](https://github.com/mrbumpy409/GeneralUser-GS) 2.0.3, the bundled sound bank | [GeneralUser GS License 2.0](../../../crates/playback/pm-bank/assets/LICENSE-GeneralUser-GS.txt) | Allowed: the license lets software carry the bank |
| [DejaVu Sans](https://dejavu-fonts.github.io/) 2.37 | Bitstream Vera and Arev licenses | Allowed with software |
| [SDL](https://libsdl.org) 3 and SDL_ttf | zlib | Allowed |
| [FreeType](https://freetype.org), inside SDL_ttf | FreeType License | Allowed: it asks for the credit that the page gives. SDL_ttf is built without HarfBuzz |
| Other code inside SDL and FreeType, such as HIDAPI and zlib | BSD, zlib, MIT or public domain | Allowed |
| The Kotlin and C++ standard libraries | Apache 2.0, the second with the LLVM exception | Allowed |
| The Rust libraries (`Cargo.lock`) | Mostly MIT, Apache 2.0 or both. `option-ext` and `audio_thread_priority` are MPL 2.0 | Allowed: the page says where their source is |
| Colombo GM GS2 (Vanilla) 17.11 by W.D. Tharinda Perera, a separate sound bank | Its file states CC BY-SA 4.0 | Not in the bundle: the app downloads it if the person agrees, and the page credits it |

The app carries no songs. The songs in the screenshots are in the public domain.

### Android TV

The same bundle runs on a television, but this page prepares no television listing. The app reaches
televisions through Play only after the owner adds Android TV as a form factor in Play Console
(Advanced settings). Play then asks for:

- at least one screenshot from a television, and a banner graphic for the listing;
- a description that says the app works on Android TV;
- a review against the [TV app quality guidelines](https://developer.android.com/docs/quality-guidelines/tv-app-quality),
  such as reaching every function with the remote;
- a 64-bit library and support for 16 KB memory pages, which the app has.

### Target version

Play asks for `targetSdk` 36 of new apps and updates. Before the step to 37, two things need work: a
tablet will turn to portrait
([why](../../../docs/architecture/android.md)), and Android will ask the person before an app may use
the local network.
