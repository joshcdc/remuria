# 05 · The sustain pedal

On a real piano, the sustain (damper) pedal lifts the felt dampers off the
strings, so notes keep ringing after you let go of the keys. Pianists use it
constantly: play a low bass note, keep it ringing with the pedal, and move your
hands up to play the rest of the chord.

## How the keyboard reports it

The pedal sends a **Control Change** message on controller **64**:

```
[176, 64, 127]   pedal down
[176, 64,   0]   pedal up
```

Some pedals send values in between (half-pedalling). remuria counts 64 and
above as down, the usual convention.

## How remuria handles it

It keeps two lists:

- **held**: keys your fingers are on right now
- **sustained**: keys you let go of while the pedal was down

What's *sounding* is both lists together, and that's what lights the keyboard
and what the chord is named from. So the bass note you tapped two seconds ago
still counts toward the chord, just as it still rings on a piano. Lifting the
pedal empties the sustained list.

The code is in `src/routes/+page.svelte` (`press`, `release` and `setPedal`).
