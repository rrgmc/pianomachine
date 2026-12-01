- The Package Builder can play a song on a running PianoMachine: on Settings, "Where songs play"
  sends a song from its row's ▶ to the app, which opens it with its suggested parts, fixes and
  transpose and plays it. The header says where the ▶ plays.
- PianoMachine listens on `127.0.0.1:7370` for songs sent from the Builder, from this computer only;
  `--api-port N` moves it and `--no-api` turns it off.
