# 02 · Naming chords

remuria builds chord names from parts instead of looking them up in a list,
so combinations like **C7♭5♭9** work without anyone typing them in.

## Step 1: forget the octaves

A C is a C whether it's C2 or C6. Every note is reduced to its **pitch class**,
`note % 12` (0 = C … 11 = B), and doubled notes collapse.

## Step 2: read the chord from each possible root

For each note that could be the root, the engine measures every other note in
semitones above it. The **core chord engine** (`chord.rs`) reads the skeleton:

| Semitones | Role |
|---|---|
| 4 / 3 | major / minor **3rd** |
| 5 / 2, with no 3rd | **sus4 / sus2** |
| 7 | perfect **5th** |
| 6 | **♭5**: dim with a minor 3rd, or 7♭5 with a major 3rd |
| 8, with a major 3rd and no perfect 5th | **♯5**: aug |
| 10 / 11 | **7 / maj7** |
| 9 | **6**, or **dim7** on a dim chord |

Whatever is left over goes to the **extensions engine** (`extensions.rs`),
which doesn't care what chord it's on:

| Semitones | Extension |
|---|---|
| 1 | ♭9 |
| 2 | 9 |
| 3 (with a major 3rd) | ♯9 |
| 5 (with a 3rd) | 11 |
| 6 (with a perfect 5th) | ♯11 |
| 8 (with a perfect 5th) | ♭13 |
| 9 (with a 7th) | 13 |

## Step 3: build the name

- With a 7th, the highest natural extension replaces the 7: C7 + 9 is **C9**,
  Cm7 + 11 is **Cm11**, Cmaj7 + 13 is **Cmaj13**.
- Without a 7th, extensions are added: **Cadd9**, **Cmadd11**. 6 plus 9 is **6/9**.
- Altered extensions go on the end: **C7♭9**, **C13♭9**, **C7♭5♭9**. They only
  count when there's a 7th, so "C add ♭13" never appears.
- Root plus 5th alone is a power chord, **C5**. Any other two notes show nothing.

## Step 4: pick the best root

Usually only one root gives a sensible reading. When several do, the simplest
wins, checked in this order:

1. has a 3rd (or sus)
2. has a 5th (perfect, ♭5 or ♯5)
3. isn't a sus chord
4. lowest **complexity**: each altered extension counts 2, each natural
   extension or ♯5 counts 1
5. if still tied, the **lowest note** wins

That's why E-G-C is **C** (from E it would need a ♭13 and has no 5th), and why
C-E-G-B♭-D with E at the bottom is still **C9**.

## Same notes, two names

Some note sets really do have two names, and the lowest note decides:

| Notes | Lowest note first | Otherwise |
|---|---|---|
| A C E G | Am7 | C6 |
| A C E♭ G | Am7♭5 | Cm6 |
| C D G | Csus2 | Gsus4 |
| C E G♭ B♭ D♭ | C7♭5♭9 | F♯7♯11 |

One known surprise: C-F-G-B♭-D (C9sus4) has exactly the same notes as **Gm11**,
and Gm11 wins because it has a real 3rd.

## Inversions: when to write G/D

The bass goes after a slash (**G/D**, "G over D") only when the lowest note
**stands apart**, an octave or more below the next note up. So D4 G4 B4 is **G**,
but D3 D4 G4 B4 is **G/D**.

## Where it is in the code

- `src-tauri/src/chord.rs`: root choice, core chord, name building, and tests
- `src-tauri/src/extensions.rs`: the extensions engine and its tests
- Run the tests with `cargo test` in `src-tauri`.
