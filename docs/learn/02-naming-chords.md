# 02 · Naming chords

## Step 1: forget the octaves

A C is a C whether it's C2 or C6. So the first thing the engine does is reduce
every note to its **pitch class**, `note % 12` (0 = C … 11 = B). Doubled notes
collapse: C3 + C4 + E4 is just {C, E}.

## Step 2: chords are shapes

A chord type is a fixed pattern of semitones (one key = one semitone) above its
root, no matter which key it's in:

| Shape | Name | Example on C |
|---|---|---|
| 0 7 | power chord (root + 5th) | C5 |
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
other notes from it, and looks the pattern up in this table. If nothing matches
it shows nothing, and a single note (or one note in octaves) also shows nothing.
The power chord is the only two-note shape. Any other pair of notes shows nothing.

## Inversions: when to write G/D

An **inversion** is a chord with a note other than the root at the bottom.
remuria writes the bass after a slash (**G/D**, "G over D") only when that bass
**stands apart**, an octave or more below the next note up, the way a left
hand plays a separate bass note under a right-hand chord:

| Played | Shows | Why |
|---|---|---|
| D4 G4 B4 | **G** | close inversion, the D is part of the chord shape |
| D3 D4 G4 B4 | **G/D** | D3 is a full octave below the next note |
| D3 G4 B4 | **G/D** | D3 is well over an octave below G4 |
| G2 G3 B3 D4 | **G** | the separate bass *is* the root, so no slash needed |

## Ties

Some note sets have two possible names. The engine tries the **lowest note**
as the root first. So C-E-G-A with C at the bottom is **C6**, but with A at the
bottom it's **Am7**.

Some sets have a surprising name. C-D-G is often called Csus2, but Csus2 isn't
in the table, so it comes out as **Gsus4**. That's also correct, since G-C-D is a
G sus4 chord.

Names use sharps only (C#, not Db) for now. Picking a key and spelling notes to
match it is planned for later.

## Where it is in the code

- `src-tauri/src/chord.rs` holds the whole engine and its tests. Run the tests
  with `cargo test` in `src-tauri`.
- `src/routes/+page.svelte` sends the sounding notes to it and shows the answer.
