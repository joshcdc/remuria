# 04 · MIDI files

A `.mid` file is a recording of MIDI messages, the same Note On / Note Off /
pedal messages a keyboard sends (see 03), each stamped with *when* it happens.
There's no audio in it, which is why a whole song is only a few kilobytes.

## Time is counted in ticks, not seconds

Each message is stored with a **delta**: how many *ticks* after the previous
message it happens. The file header says how many ticks make one beat (often
480 or 960), and **tempo** messages say how long a beat lasts, in microseconds.
The default is 500,000 µs, which is 120 beats per minute.

So converting to milliseconds is:

```
ms = ticks × (microseconds per beat) / 1000 / (ticks per beat)
```

The tempo can change mid-song, so `src-tauri/src/midifile.rs` walks through
the events in order and switches rate whenever it meets a tempo message.

## Tracks

A file can hold several **tracks** (piano, bass, strings …), each with its own
list of deltas. remuria merges them all onto one timeline, so chords are named
from every part together. The one exception is **channel 10**, which by
convention holds drums: those "notes" are drum sounds, not pitches, so they're
skipped.

## Playback

Rust hands the UI a list of `[time in ms, message]` pairs.
`src/routes/+page.svelte` starts a clock and, about 60 times a second, plays
every message whose time has come, through exactly the same path as a real
keyboard. That's why chords, lit keys and the pedal all just work for files too.

Pausing lets go of every sounding note. When you resume, notes that were held
across the pause stay silent until they're played again. That's fine for
checking chords, and something to improve if playback becomes a bigger feature.
