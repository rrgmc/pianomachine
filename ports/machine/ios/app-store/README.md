# PianoMachine on the App Store

What the owner needs to create the app in App Store Connect: the texts and pictures of its page, and
suggested answers for its forms. These are drafts: nothing was sent to Apple yet. How to build the app
is in [the notes on iOS](../../../../docs/architecture/ios.md).

## Texts

They are in [`listing/`](listing), one folder per language, each text in a file of its own.

| Field | File | Limit |
|---|---|---|
| Name | `name.txt` | 30 characters |
| Subtitle | `subtitle.txt` | 30 characters |
| Promotional text | `promotional-text.txt` | 170 characters |
| Description | `description.txt` | 4,000 characters |
| Keywords | `keywords.txt` | 100 bytes, so an accented letter counts as two |
| Notes for the reviewer | `listing/review-notes.txt`, in English only | 4,000 bytes |

To check the lengths after a change, from this folder:

```sh
python3 - <<'PY'
import pathlib
limits = {"name": 30, "subtitle": 30, "promotional-text": 170, "description": 4000,
          "keywords": 100, "review-notes": 4000}
in_bytes = {"keywords", "review-notes"}
for path in sorted(pathlib.Path("listing").rglob("*.txt")):
    text = path.read_text(encoding="utf-8").strip()
    length = len(text.encode()) if path.stem in in_bytes else len(text)
    print(path, length, "OK" if length <= limits[path.stem] else "TOO LONG")
PY
```

Rules the texts follow, from Apple's
[review guidelines](https://developer.apple.com/app-store/review/guidelines/):

- The description says that the app starts without songs, and how to get some.
- They name no other mobile platform and no price.
- The name is longer than the app's own, because "PianoMachine" alone may already be taken in the store.
- The notes for the reviewer say how to install the sample songs, because the app starts empty, and how to
  turn on All parts, because a song opens with no part shown.

## Pictures

| Device | Size | Folder |
|---|---|---|
| iPhone, 6.9 inches | 1260 × 2736 | `screenshots/<language>/iphone/` |
| iPad, 13 inches | 2752 × 2064 | `screenshots/<language>/ipad/` |

They show the sample songs, drawn by the app's own `--screenshot` in the simulators iPhone Air and iPad
Pro 13-inch (M5), so their sizes are those that Apple asks for. The app takes no switches on a device. To
take the pictures again, hand some to `parse_args` in `crates/machine/pianomachine/src/phone.rs`, for
example from a variable set with `SIMCTL_CHILD_`, build with
`tools/port/machine/ios/build.sh --release --sim-only`, and do not commit that change. The switches are
like those of `tools/dev/screenshots.sh`:

- `--locale en` or `--locale pt-BR`, and lane names in the same language.
- On the iPhone at 9 seconds, where the line of the lyrics fits the screen.
- The song list with `--soundfont` and the bundled bank, or a notice about the bank covers the last songs.
- Save them as JPEG, or remove the transparency channel of a PNG. Apple refuses transparency.

The iPhone has no picture of a staff, because its narrow screen shows only one bar.

## App information

| Field | Value |
|---|---|
| Bundle ID | `com.rrgmc.pianomachine` |
| Main language | English (U.S.) |
| Category | Music, and Education as the second one |
| Price | Free |
| Countries | All except France and mainland China. France asks for a declaration about encryption, and mainland China for more declarations |
| Website | <https://rrgmc.github.io/pianomachine/> |
| Support | <https://github.com/rrgmc/pianomachine/issues> |
| Privacy policy | <https://github.com/rrgmc/pianomachine/blob/master/docs/PRIVACY.md>, and [in Portuguese](https://github.com/rrgmc/pianomachine/blob/master/docs/PRIVACY.pt-BR.md) |

## Suggested answers

The owner gives these answers to Apple, and has to agree with each one.

| Form | Suggestion | Reason |
|---|---|---|
| App privacy | No data collected. | The developer receives nothing. Songs, settings and codes stay on the device and the home network. |
| Age rating | No to every question. | The app has no such content of its own, no contact between people and no browser of its own. |
| Content rights | The owner decides. "Yes, and I have the rights" is the careful answer. | The app contains a sound bank by others, under a license that allows it, and public domain tunes. It also plays the songs that people add. |
| Encryption | Standard algorithms other than Apple's, and not available in France. | The downloads bring their own TLS library. |
| Sign-in for the reviewer | Not needed. | There are no accounts. |
