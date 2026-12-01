Create an app to help learn playing song using midi/kar files, similar to Synthesia (https://synthesiagame.com/).

It will have a similar approach of https://github.com/rrgmc/karaokemachine: SDL app, Rust, curated song packages.

It can have see my other project https://github.com/rrgmc/ticktapdrum for how to do MIDI input and output, but these won't be required.

It won't be just for learning piano, it will be to learn and/or play any instrument. You can disable the instrument(s) that you will be playing, and use it as an accompainment.

The curation score/suitability will be a little different from KaraokeMachine. In addition to the file quality, it will measure how well the instruments are separated and can be easily separated for learning or just live playing.

Loading songs from packages will be similar to KaraokeMachine, an external app remote, or a built-in in platforms which support it.

The apps will have a PM prefix instead of KM. It will have a Package Builder like karaokemachine. It should be possible to somehow get favorites/user scores from karaokemachine package builder, might not be in the first versions.

The main window will need to allow more interaction, like enabling/disabling instruments, pausing/rewinding, etc.

In the curation, it will be REQUIRED to mark which instruments are available and can be turned on/off, it will be part of the package metadata. So there needs to be a way to test the songs, check the channels.

Not sure if possible, but sometimes some instruments use more than 1 channel, sometimes the same instrument plays sometimes in 1 channel, sometimes in other, must see if possible to disable/enable things in parts of multiple channels.

It should be portable to run in multiple platforms, MIDI in/out must be possible to be a compilation feature flag.

It will recommend the Colombo soundfont also.

Initially my idea is that each note is always the same color (example: F is always blue, C is always green, etc), we will explore ideas.

If there are lyrics in the file, they will show similar to the karaoke app, at the top or the middle of the screen.

We might in the future create a repository for common code between karaokemachine and pianomachine, but for now copy things if needed.

References:
* https://synthesiagame.com/
* https://github.com/AlexITC/piano-practice-app
* https://github.com/linthesia/linthesia
* https://github.com/PolyMeilex/Neothesia

