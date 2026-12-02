# Plan: song views

**What**: a song's parts saved by the player as named views, put back with one click, kept on the
player's device by the song's hash, and moved between devices as an exported folder. Why, and what
is settled, is [the decision](../decisions/parts.md#a-songs-parts-can-be-saved-as-views-kept-by-the-player).

## Milestones

1. **The store** (in the app crate, beside `settings.rs`): `views/<hash>.json` in the per-user config
   folder, one file a song, holding a list of views; `PM_VIEWS` for another folder, set and empty
   for none. A view holds its name, the grouping (curated or by channel), and per part its key and
   its play, mute, solo, hide switches and roll, plus the number of rolls. A file that does not
   parse is kept as `.bad`, as `settings.json` is; a missing or unknown key is no error.
2. **The song's hash in the app**: the full SHA-256 of the file's bytes, hex, as the Builder's song
   id. A package's song already carries `content_hash` (`sha256:<hex>`); check it is the hash of
   the bytes the Builder hashed (the original file, not one with fixes applied), else the same song
   gets two keys. A loose file is hashed when it opens, off the audio thread.
3. **Saving and applying in the app**: save the current parts as a view (named), apply, rename,
   delete, from the control strip and with keys; listed in the keys sheet. Applying a by-channel
   view on a curated song switches the grouping first, as the switch does. Parts matched by key
   (channel for by-channel, name and channels for curated); parts not found are left as they are
   and the status says the view applied in part. `pm-api` gets the views of the open song and
   applies one, for a later phone remote.
4. **Export and import**: Export writes every song's file into a chosen folder; Import reads a
   chosen folder, only when pressed. New songs are taken, identical ones skipped, and differing
   ones counted and put to the player as append (a name already used gets " 2") or overwrite. The
   folder picker is the app's own window, as the song list is.
5. **The README and the keys sheet**, in the change that makes views usable.

## Open questions

- **Where the views sit on screen**: a row in the parts panel, a menu on the strip, or number
  keys for the first nine. To be tried on real songs.
- **One append/overwrite answer for the whole import, or song by song**: one question with the
  count is the proposal, with a "decide for each song" choice.
- **A view starred to open by default** for its song: left out until asked for, since the decision
  keeps a song opening as it always has.

## Later, not decided

- **Views suggested by a package**: the curator ships starting views, shown as the package's and
  not editable, which the player copies to their own. Needs a decision and a manifest field.
- **Sync over the home network** between two running PianoMachines through `pm-api`, as
  KaraokeMachine's remotes refresh from the machine; the same append/overwrite question applies.
- **A cloud provider's API** (such as an app folder), the one way to sync in the background on
  iOS; it needs an app registered with the provider and a sign-in, so only if the folder and the
  home network prove not enough.
