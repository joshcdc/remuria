# 02 · Naming intervals and chords

## Step 1: forget the octaves

A C is a C whether it's C2 or C6. So the first thing the engine does is reduce
every note to its **pitch class**, `note % 12` (0 = C … 11 = B). Doubled notes
collapse: C3 + C4 + E4 is just {C, E}.

It also remembers the **bass**, the lowest note actually played, because the bass
changes what we call the chord.

## Step 2: count what's left

| Pitch classes | Shows |
|---|---|
| 0 or 1 | nothing (a single note, or the same note in octaves) |
| 2 | both notes and the **interval**, measured from the bass up: **C–E major 3rd**. A root plus a perfect 5th is shown as a **power chord**: **C5** |
| 3 or more | a **chord name**, or nothing if no shape matches |

## Intervals

An interval is the distance between two notes, counted in semitones (one key):

| Semitones | Name | | Semitones | Name |
|---|---|---|---|---|
| 1 | minor 2nd | | 7 | perfect 5th |
| 2 | major 2nd | | 8 | minor 6th |
| 3 | minor 3rd | | 9 | major 6th |
| 4 | major 3rd | | 10 | minor 7th |
| 5 | perfect 4th | | 11 | major 7th |
| 6 | tritone | | | |

Measuring from the bass up means the order matters: C below E is a **major 3rd**
(4 up), but E below C is a **minor 6th** (8 up). They're *inversions* of each
other, and they always add up to 12.

## Chords are shapes

A chord type is a fixed pattern of semitones above its root, no matter which key
it's in:

| Shape | Name | Example on C |
|---|---|---|
| 0 4 7 | major | C |
| 0 3 7 | minor | Cm |
| 0 3 6 | diminished | Cdim |
| 0 4 8 | augmented | Caug |
| 0 5 7 | suspended 4th | Csus4 |
| 0 4 7 10 | dominant 7th | C7 |
| 0 4 7 11 | major 7th | Cmaj7 |
| 0 3 7 10 | minor 7th | Cm7 |
| 0 4 7 9 | sixth | C6 |
| 0 2 4 7 | added 9th | Cadd9 |

To name a chord, the engine tries each played note as the root, measures the
other notes from it, and looks the pattern up in this table.

## Inversions and ties

- It tries the **bass note first**. If that works, it's the name. So C-E-G-A with
  C at the bottom is **C6**, but with A at the bottom it's **Am7**. Same four
  notes, two names: the bass decides.
- If another note is the root, the bass is added after a slash: E-G-C is **C/E**
  ("C over E").
- Some sets have a surprising name. C-D-G is often called Csus2, but Csus2 isn't
  in the table, so it comes out as **Gsus4/C**. That's also correct: G-C-D is a
  G sus4 chord.

Names use sharps only (C#, not Db) for now. Picking a key and spelling notes to
match it is planned for later.

## Where it is in the code

- `src-tauri/src/chord.rs` holds the whole engine and its tests. Run the tests
  with `cargo test` in `src-tauri`.
- `src/routes/+page.svelte` sends the held notes to it and shows the answer.
