# 06 — Turning sound into numbers

Up to now Remuria only understood MIDI: a keyboard *telling* it "C4 pressed". A microphone
tells it nothing like that. It only hears air pressure wobbling. This milestone is the first
step of the audio phase: getting that wobble into the app and showing how loud it is.

## What a microphone gives you

Sound is air pushing and pulling. A microphone measures that push and pull tens of thousands of
times a second (usually 44,100 or 48,000 times — the **sample rate**). Each measurement is
one **sample**: a number from −1.0 (pulled all the way) to +1.0 (pushed all the way).

So one second of mic audio is just ~48,000 numbers. No notes, no names — those come later
(milestone A2), when a small model looks at these numbers and works out which pitches are in them.

## The level meter

The green bar is the loudest sample in each 1/20th of a second.

- It uses **decibels** (dB), because ears judge loudness by ratios, not raw amounts: twice the
  signal doesn't sound twice as loud. The bar runs from −60 dB (very quiet) to 0 dB (the loudest
  the mic can record).
- It turns **red** when the sound hits the ceiling (**clipping**). Clipped audio is flattened
  and distorted, which will confuse note detection. If you see red, move the mic back or turn
  its input volume down in Windows sound settings.

A good level for transcription: the bar mostly in the middle, never red.

## Try it

1. Click **Listen**. The name of your default microphone appears.
2. Talk, clap or play: the bar should move.
3. Click **Stop listening**.

If nothing happens: Windows Settings → Privacy & security → Microphone → turn on
"Let desktop apps access your microphone". To use a different mic, set it as the default
input in Windows sound settings (choosing one inside the app can come later).
