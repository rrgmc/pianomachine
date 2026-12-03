# Plan: song views

**What**: a song's parts saved by the player as named views, put back with one pick, kept on the
player's views folder by the song's hash, which a cloud drive can keep in step between devices. Why, and what
is settled, is [the decision](../decisions/parts.md#a-songs-parts-can-be-saved-as-views-kept-by-the-player);
how the app does it is [the architecture note](../architecture/app.md#song-views).

## Milestones

1. **The views folder, the song's hash, saving and applying, saving to and loading from another
   folder, the view's name and its change mark** (*done* 2026-12-02).
2. ~~**Views over the API**~~: dropped 2026-12-03 with the phone remote that asked for it; see
   [There is no phone remote](../decisions/interface.md#there-is-no-phone-remote). Nothing else
   wants to list or apply a view from outside the app.

Every milestone is settled, so this plan holds only the open questions below.

## Later, not decided

- **A view starred to open by default** for its song: left out until asked for, since the decision
  keeps a song opening as it always has.
- **Views suggested by a package**: the curator ships starting views, shown as the package's and
  not editable, which the player copies to their own. Needs a decision and a manifest field.
- **Sync over the home network** between two running PianoMachines through `pm-api`, as
  KaraokeMachine's remotes refresh from the machine; the same append/overwrite question applies.
  This is the one thing left that would put views on the API, and it is between two full apps, not
  a remote.
- **A cloud provider's API** (such as an app folder), the one way to sync in the background on
  iOS; it needs an app registered with the provider and a sign-in, so only if the folder and the
  home network prove not enough.
- **Saving to and loading from a folder, and choosing the views folder, from the song list**,
  without a song open: the list is reached from a song for now.
