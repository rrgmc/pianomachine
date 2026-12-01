# Yamaha arranger keyboards over MIDI

> A research note: findings, not commitments. See [`README.md`](README.md).

What a Yamaha arranger keyboard (PSR-SX, Tyros, Genos) sends and expects over MIDI, as it bears on
PianoMachine playing a song to one and reading the keys played on it. Each point says whether it
was **measured** on a PSR-SX arranger (2026-12-01, Windows 11), **read** in Yamaha's manuals, or
**inferred**.

## What it sends: the hands on 1 to 4, the style on 9 to 16

- **Read**: the PSR-SX900/SX700 Reference Manual gives the default channels as 1 to 4 for the
  keyboard parts (Right 1, Left, Right 2, Right 3), 5 to 8 for the Multi Pads and 9 to 16 for the
  style parts. Its MIDI Settings, Transmit page sets which parts go out on which channel, and its
  preset MIDI templates change that, so a player can move them. The PSR-SX920/SX720 manual is the
  one for the current models.
- **Measured**: the hands alone sent notes on channel 1 (right) and 4 (left). With layered voices
  on, the right hand came on 1, 2 and 3 at once, the same keys on each. While a style played, its
  drums came on 10, and its other parts on 11, 12 and 16, notes no hand played.
- **Measured**: it also sends program and controller changes on 1 to 3 when a voice changes (bank
  select, RPN, volume, pan, reverb and the like), a steady stream of Yamaha SysEx (90 messages in
  45 seconds, manufacturer ID `43`), and Active Sensing about 5 times a second.
- **Bearing**: an input read on every channel lights keys for the style's parts and sends them
  thru. Reading 1 to 4 once a Yamaha SysEx has arrived matches the manual's default
  ([decision](../decisions/playback.md#midi-in-and-out-are-a-build-feature)).

## What it expects: General MIDI mode, or the drums turn into a piano

- **Measured**: a song's bank select 0 and program 0 on channel 10, as some General MIDI files
  send, made the keyboard play the drum part as a piano; so did PianoMachine's own reset, which
  sent the same. GM System On (`F0 7E 7F 09 01 F7`) before the song fixed it: channel 10 played
  drums whatever bank select followed.
- **Inferred**: the keyboard receives in its own XG-style mode, where bank select MSB 127 on
  channel 10 means drums and 0 means a melodic bank; General MIDI mode ignores bank select. Not
  read in a Yamaha manual.
- **From TickTapDrum** (measured there on the same keyboard model): given note-ons it never saw
  end, it fell silent about 20 seconds into a beat, over Bluetooth and over a cable, probably out
  of voices. A note-off for each note, and one before a repeated note-on on a key still sounding,
  keeps it playing. TickTapDrum also notes that its XG drum kits put sounds on keys 13 to 34, which
  General MIDI leaves empty, and that its lowest key sends 24.

## Active Sensing, and a keyboard switched off

- **Measured**: about 5 messages a second (every 180 to 230 ms) while on. Switched off with its
  Bluetooth adapter left powered, the adapter's port stayed listed in Windows; PianoMachine's
  watch saw the Active Sensing stop and dropped the output within a second, and opened it again
  when the keyboard was switched back on.

## USB: an old Yamaha driver can hide the port

- **Measured**: on Windows 11 the keyboard's USB TO HOST port first appeared as nothing: an old
  Yamaha USB-MIDI driver (3.1.4, 2015) had taken the device and would not load (Device Manager's
  Code 39). With that driver package removed (`pnputil /delete-driver <oemN.inf> /uninstall`),
  Windows' own class driver took it as "Digital Keyboard" (output and "MIDIOUT2 (Digital
  Keyboard)"). With Yamaha's current driver installed instead, it is listed as "Digital
  Keyboard-1" and "Digital Keyboard-2".
- **Measured**: over USB, a dense song (82 messages in its busiest 100 ms) played tight.

## Sources

- [PSR-SX900/SX700 Reference Manual](https://data.yamaha.com/files/download/other_assets/7/1279207/psrsx900_en_rm_b0.pdf)
  (MIDI Settings, channels).
- [PSR-SX920/SX720 Reference Manual](https://data.yamaha.com/files/download/other_assets/5/2328055/PSR-SX920_reference_manual_En_B0.pdf).
- [Yamaha FAQ: settings and connections for external MIDI control](https://faq.yamaha.com/usa/s/article/U0002253).
- TickTapDrum's `docs/DESIGN.md` (milestones 9 and 14) and `dm-midi`'s `input.rs`.
