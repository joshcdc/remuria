# 01 · Notes, numbers and the keyboard

## Every key is a number

Music software numbers every key with a **MIDI note number**. Middle C is **60**,
and each key up or down (black or white) adds or subtracts 1. A full piano runs
from **21** (A0, the lowest key) to **108** (C8, the highest).

| Note | Number |
|---|---|
| A0 (lowest key) | 21 |
| C4 (middle C) | 60 |
| A4 (the tuning A) | 69 |
| C8 (highest key) | 108 |

Twelve keys make an octave, so `note % 12` (the remainder after dividing by 12)
tells you the letter name: 0 = C, 1 = C#, 2 = D … 11 = B. And `note / 12 - 1`
gives the octave number. That is how the keyboard labels its C keys.

## From number to sound

Each step up multiplies the frequency by the 12th root of 2 (about 1.059), so
12 steps exactly double it, which is an octave. Starting from A4 = 440 Hz:

```
frequency = 440 × 2^((note − 69) / 12)
```

Middle C (60) works out to about 261.6 Hz. This one line is how the temporary
synth turns a key into a pitch.

## What the synth does

`src/lib/synth.ts` makes one simple tone per key (a *triangle wave*, softer than
a beep) and shapes its volume over time, called an *envelope*:

- **attack**: rises to full volume in 5 ms, like a hammer hitting a string
- **decay**: slowly fades while you hold the key, like a string ringing out
- **release**: fades out in about 50 ms when you let go

A real piano sounds richer because each note is a stack of harmonics (see the
chat notes on the Fourier transform), but this is enough to hear chords.

## Where it is in the code

- `src/lib/Piano.svelte` draws the 88 keys. Black keys sit on the line after
  certain white keys (the pattern repeats every 12 notes).
- `src/routes/+page.svelte` maps your computer keys to notes over two octaves,
  C3 to C5, in the two-row layout used by FL Studio and trackers:
  - top row **Q W E R T Y U I** = white keys C3–C4, with **2 3 5 6 7** as the black keys
  - bottom row **Z X C V B N M ,** = white keys C4–C5, with **S D G H J** as the black keys
  - C4 is on both rows (**I** and **Z**), so either hand can reach it
