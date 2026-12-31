# Failures

> Product decisions, each with the reasoning that produced it: what the product must do, and why
> it is that way. Part of [`docs/decisions/`](README.md); how the thing is built is in
> [`docs/ARCHITECTURE.md`](../ARCHITECTURE.md).

## Every failure is shown, with its reason

**Every failure is shown in the window with its reason, quoted from the library that raised it, and
logged.** Nothing fails silently, and nothing falls back to a sound the player did not choose
without saying so.

## What each failure does

| Failure | Handling |
|---|---|
| No SoundFont configured, or the bank does not load | Play with the bundled GM bank; a notice gives the reason and says Colombo sounds better (2026-12-02: no longer how to set it, as a notice names no option or variable; the README says how). With none set it is shown in the song list; a bank set that fails is a problem on both screens (2026-12-01). Since 2026-12-31 the question about Colombo stands in for the notice, which only `--no-download` and a screenshot still show. |
| Audio device fails to open or disappears | Pause the song, show the error, retry opening on the next play ([below](#a-lost-audio-device-is-opened-again-on-the-next-play)). |
| MIDI file does not parse | The song is listed but marked unplayable, with the reason when it is selected and when it is opened; the rest of the catalog works. |
| MIDI file parses but has no notes | As above: unplayable, "no notes". |
| Package is corrupt or truncated | Refuse the package as a whole, naming the file and the reason; other packages load. |
| Package schema newer than the app | Refuse it: "needs a newer PianoMachine (schema N)". |
| Package schema older and still supported | Read it; one no longer supported is refused like a newer one. |
| A part's selector matches no notes | The Builder refuses to package it; in a package already built, the part is shown but disabled. |
| A note matches selectors of two parts | The Builder refuses overlapping parts, naming the notes; a package that has them anyway is refused when the song is opened. Automatic parts never overlap. |
| A selector names a channel or track the file lacks | The Builder refuses; at play time the selector is ignored and logged. |
| MIDI out port missing or disconnected (`midi` feature) | Fall back to the built-in synthesizer with a notice; switch back when the port returns, with a notice. The port list is looked at every second; a failed send counts at once. The title row's port tag says which plays. |
| MIDI out port listed but will not open (another program holds it) | As missing, with the system's reason in the notice; tried again every second. |
| MIDI in port missing or disconnected | Stop lighting keys (none stays lit) and end the notes and pedal thru was playing from it (none hangs), show a notice; reconnect when it returns, with a notice. |
| A song by channel has more than 16 channels' worth of parts (several ports) | Automatic parts are per channel, as the synthesizer hears them, so ports sharing a channel share a part; a package's selectors can still split them by track. |
| No system font found | Draw text in SDL's debug font, with a notice saying so (until 2026-12-02 it said to set `PM_FONT`, which the README now says). |
| The API's port is in use (another PianoMachine) | Start without the API, with a notice naming the port; everything else works. |
| A song sent to the API does not read | Refuse it in the reply, with the reason; what is on the screen stays. |
| The Builder's ▶ is set to the app and the app does not answer | Say so in the toast, with the address and the reason; play nothing here. |

## A lost audio device is opened again on the next play

**When the audio stream reports an error, or no device opened at the start, the song stops where it
was and the reason stays on the screen; the next Play (Space) opens the output again and, if it
opens, carries on from there as if nothing had happened** (2026-11-30): the same SoundFont, the same
song with its mutes, speed, loop, transpose, metronome and count-in, at the same position, and on
the MIDI output if it was playing there. A try that fails says why and leaves the song waiting.

**When the device goes away or changes, the output is opened again at once, on what is now the
default device, and the song plays on if it was playing** (2026-12-01). Connecting Bluetooth
headphones makes them the default and ends the old stream; the sound should follow them, as it
does in KaraokeMachine, without a key. Only that one try is made at once: if no device opens, the
song waits for Space as above. Only a device gone or changed ends a stream; an underrun is logged
and the stream carries on.

The device is not otherwise watched or retried on a timer. Opening one can take seconds, a device
being switched over may come back as a different one, and the moment the player wants sound is the
moment they press Play; a retry then is one they asked for and see the answer to. While the output
is gone the arrows and Home still move where the song waits, so the player can go back a few
seconds before playing again. A restart is never needed.

## Unplayable songs are found after the list opens

**Every song of the catalog is checked on a thread once the app has started, by loading it as
opening it would; the browser marks each song found unplayable as the answer arrives**
(2026-11-30). Reading and parsing every MIDI file before showing the list would make a large
catalog slow to start, and holding a check in each package would trust what a package says over
what this build can read. The check goes in title order, so the top of the list is known first;
until a song is checked it looks playable, and opening it still says why it does not play. Results
are held in memory only, so a package changed on disk is checked again at the next start.

An unplayable song stays in the list, dimmed and marked "Unplayable", with the reason after it when
it is selected; the footer counts them. It is not hidden, so a player looking for it learns why it
does not play.
