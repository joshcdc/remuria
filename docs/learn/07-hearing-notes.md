# 07 — Hearing notes

In A1 the app could tell *how loud* the microphone was. Now it can tell *which notes* are
playing, light them on the keyboard, and name the chord, using the same chord engine as MIDI.

## The model: Basic Pitch

Working out notes from raw sound is hard to write by hand: a single piano note isn't one
pitch but a stack of them (the note plus quieter **overtones** at 2×, 3×, 4× its frequency),
and in a chord those stacks overlap. So we use a small trained model, **Basic Pitch**, made
by Spotify and free to use (Apache-2.0). It's only 230 KB and runs on the CPU, inside the app,
with no internet.

Basic Pitch listens to exactly **2 seconds** of sound at a fixed sample rate (22,050 samples a
second). It answers with a grid: for every ~12 ms slice of those 2 seconds, and for each of
the 88 piano keys, a number from 0 to 1 saying how sure it is that key is sounding.

## How the app uses it

About 10 times a second:

1. Take the last 2 seconds from the microphone, mixed to mono, and convert it to 22,050 Hz.
2. Ask Basic Pitch for its grid.
3. Look at the **last half-second**, but skip the newest ~0.2 s. The model is shaky right
   at the edge, because it can't yet hear what comes next.
4. A key counts as **heard** if the model is at least 35% sure for a few slices in a row.
   That ignores one-slice blips.
5. Light those keys and send them to the chord engine.

Because it gathers notes over half a second, a **broken chord (arpeggio)** is named as a chord:
play C, then E, then G quickly, and you get "C". The cost is delay: a note shows up a bit
late and fades a bit after you stop. That's the trade we chose, accuracy over speed.

If the mic is nearly silent, the app doesn't ask the model at all and shows nothing.

## Try it

1. Click **Listen**.
2. Play or sing a single note: its key lights (single notes don't get a name).
3. Play a chord, or an arpeggio: the keys light and the name appears.

Things that confuse it: very loud sound (the meter goes red), heavy reverb, and lots of
background noise. The numbers above (35%, half a second) are first guesses. Tell me what
feels wrong when you play real music and we'll tune them.
