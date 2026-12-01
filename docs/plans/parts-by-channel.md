# Plan: playing a packaged song by channel

**What**: the app's parts panel switches a song from a package between its curated parts and parts
by channel, starting the song again; the decision is
[A packaged song can be played by channel instead of its curated parts](../decisions/parts.md#a-packaged-song-can-be-played-by-channel-instead-of-its-curated-parts).

## Milestones

1. **Opening a song with either set of parts**: the app's song opening takes which parts to use;
   by channel is the loose file's automatic parts, on the package's file with its fixes and default
   transpose.
2. **The switch**: a *Curated / By channel* control on the parts panel, shown only for a song from a
   package; switching reopens the song from the beginning.
3. **Later, if starting again proves annoying**: keep the position across the switch.
