# Bluetooth MIDI adapters for a keyboard

> A research note: findings, not commitments. See [`README.md`](README.md).

Which Bluetooth MIDI adapters connect a keyboard to the computer well, as it bears on
PianoMachine playing whole songs over one. Each point says whether it was **measured**
(2026-12-01, Windows 11 with Windows MIDI Services' Bluetooth LE transport, a preview), **read**
in a maker's page or a review, or **inferred**. Prices are rough and were not checked.

## Why a busy song drags over Bluetooth

- **Measured**: a song played back to back to the same keyboard by USB and through a 5-pin
  Bluetooth adapter: USB tight, Bluetooth dragging a little in the busy parts; a sparse scale
  sounded even. PianoMachine handed every message to Windows within about 5 ms both ways, so the
  delay comes after. Thinning the song (`--midi-thin`, `W`) left out 40% of a busy passage and
  played tighter.
- **Inferred**: the 5-pin cable behind a DIN adapter carries 31,250 baud, about 1,000
  three-byte messages a second; the song's busiest 100 ms fill about 80% of it before the radio.
- **Read**: a Bluetooth LE connection sends packets once per connection interval, which the
  central (Windows, iOS) chooses: 7.5 ms at the least, Apple's guidance 15 ms or more, and about
  20 bytes a packet at the default MTU. So a few packets per interval cap a burst.

## The adapters

| Adapter | Plugs into | On Windows | Read about it |
|---|---|---|---|
| Yamaha MD-BT01 | 5-pin MIDI IN/OUT | Only through Windows MIDI Services' Bluetooth preview; plain WinMM does not list it | Yamaha lists iOS and Mac only and warns some data may be lost; forum reports of trouble on Windows |
| Yamaha UD-BT01 | USB TO HOST | Not supported by Yamaha | iOS and Mac only; compatible keyboards listed up to the PSR-SX700/SX900 |
| CME WIDI Master | 5-pin MIDI IN/OUT | With a WIDI Bud Pro in the PC, a class-compliant USB MIDI device, no Windows Bluetooth | BLE 5; powered by the keyboard's MIDI OUT; still behind the 5-pin cable |
| CME WIDI Uhost | USB TO HOST (as a USB host, with an OTG cable) | With a WIDI Bud Pro, the same | Skips the 5-pin cable; a review measured 6 to 8 ms to a Bluetooth 5.2 PC; one says it fails through USB hubs |
| CME WIDI Bud Pro | The computer's USB | Shows as a class-compliant USB MIDI device | CME: as low as 3 ms between two WIDI devices; driverless on Windows, macOS, iOS, Android, Linux |

- **Inferred**: for a keyboard with USB TO HOST, a WIDI Uhost on the keyboard and a WIDI Bud Pro in
  the computer avoids both weak links seen here, the 5-pin cable and Windows' own Bluetooth
  transport. Nobody was found reporting it with a PSR-SX720 in particular; other USB-host boxes
  are reported to work with Yamaha's USB TO HOST ports. The Uhost needs a USB-B OTG cable for the
  keyboard's USB-B port, sold in a pack with it.
- **Not checked**: whether WIDI to WIDI negotiates a shorter connection interval than Windows'
  own stack; any WIDI device with these songs.

## Sources

- [Yamaha MD-BT01](https://usa.yamaha.com/products/music_production/accessories/md-bt01/features.html)
  and the [UD-BT01/MD-BT01 compatibility list](https://USA.Yamaha.com/files/download/other_assets/1/1558981/UD-BT01_MD-BT01_Compatible_Apps_and_Products_List_0331.pdf).
- [psrtutorial forum on the MD-BT01 and Windows](https://forum.psrtutorial.com/index.php/topic,64353.0.html);
  [MD-BT01 reviews](https://www.thomannmusic.com/yamaha_md_bt01_wireless_midi_adapter_reviews.htm).
- [CME WIDI Bud Pro](https://www.cme-pro.com/widi-bud-pro/);
  [WIDI Uhost and Bud Pro announcement](https://midi.org/cme-takes-next-step-in-bluetooth-midi-with-widi-uhost-and-widi-bud-pro);
  [WIDI Uhost reviews](https://www.thomannmusic.com/cme_widi_uhost_reviews.htm).
- [BLE throughput primer](https://interrupt.memfault.com/blog/ble-throughput-primer);
  [Apple developer forum on BLE MIDI intervals](https://developer.apple.com/forums/thread/773555).
