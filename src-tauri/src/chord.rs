//! The core chord engine: picks the root and reads the 3rd, 5th and 7th, then
//! hands the leftover notes to the extensions engine and builds the name.
//! Octaves are ignored. A slash bass (G/D) is shown only when the lowest note
//! stands apart: an octave or more below the next note.

use crate::extensions;

const NAMES: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];

#[derive(Clone, Copy, PartialEq)]
enum Third { Maj, Min, Sus2, Sus4, No3 }
#[derive(Clone, Copy, PartialEq)]
enum Fifth { P5, Flat5, Sharp5, No5 }
#[derive(Clone, Copy, PartialEq)]
enum Seventh { Dom7, Maj7, Dim7, Six, No7 }
use {Fifth::*, Seventh::*, Third::*};

/// How simple a reading is; lower wins: (no 3rd or sus, no 5th, is sus, complexity),
/// where complexity counts 2 per altered extension and 1 per natural one or ♯5.
type Rank = (bool, bool, bool, usize);

/// `notes` are MIDI note numbers (60 = middle C), in any order.
pub fn describe(notes: &[u8]) -> Option<String> {
    let mut sorted = notes.to_vec();
    sorted.sort();
    let lowest = *sorted.first()?;
    let bass = lowest % 12;
    let bass_apart = sorted.get(1).is_some_and(|&next| next - lowest >= 12);

    // Bitmask of the 12 pitch classes present.
    let set: u16 = notes.iter().fold(0, |s, n| s | 1 << (n % 12));

    // Read the chord from every possible root and keep the simplest reading.
    // The lowest note goes first, so it wins ties (C6 over Am7, Csus2 over Gsus4).
    let roots = std::iter::once(bass).chain((0..12).filter(|&pc| pc != bass && set & 1 << pc != 0));
    let (_, root, name) = roots
        .filter_map(|root| read(root, set).map(|(name, rank)| (rank, root, name)))
        .min_by_key(|(rank, _, _)| *rank)?;

    let name = format!("{}{}", NAMES[root as usize], name);
    Some(if root != bass && bass_apart { format!("{name}/{}", NAMES[bass as usize]) } else { name })
}

/// Reads the notes as a chord on `root`. Returns the name without the root letter.
fn read(root: u8, set: u16) -> Option<(String, Rank)> {
    // The notes as semitones above this root (bit 0 = the root itself).
    let rel: u16 = (0..12).filter(|&i| set & 1 << ((root + i) % 12) != 0).fold(0, |m, i| m | 1 << i);
    if rel == 1 | 1 << 7 {
        return Some(("5".into(), (true, false, false, 0))); // power chord: root + 5th only
    }

    let mut left = rel & !1; // notes not yet explained
    let mut take = |i: u8| {
        let hit = left & 1 << i != 0;
        left &= !(1 << i);
        hit
    };
    let third = if take(4) { Maj } else if take(3) { Min } else if take(5) { Sus4 } else if take(2) { Sus2 } else { No3 };
    let fifth = if take(7) {
        P5
    } else if third == Min && take(6) {
        Flat5
    } else if third == Maj && take(8) {
        Sharp5
    } else if third == Maj && take(6) {
        Flat5
    } else {
        No5
    };
    let seventh = if take(10) {
        Dom7
    } else if take(11) {
        Maj7
    } else if third == Min && fifth == Flat5 && take(9) {
        Dim7
    } else if take(9) {
        Six
    } else {
        No7
    };

    // Don't force a name: needs a 3rd plus a 5th, 6th or 7th, or a sus chord with its 5th.
    let has_third = matches!(third, Maj | Min);
    let sus = matches!(third, Sus2 | Sus4);
    if !(has_third && (fifth != No5 || seventh != No7) || sus && fifth == P5) {
        return None;
    }
    let ext = extensions::read(left)?;
    // A dim7 with extra notes is almost always a 7♭9 chord on another root.
    if seventh == Dim7 && left != 0 {
        return None;
    }
    // Altered extensions (♭9, ♯9, ♯11, ♭13) only make sense on top of a 7th.
    let has7 = matches!(seventh, Dom7 | Maj7);
    if !has7 && !ext.altered.is_empty() {
        return None;
    }

    // With a 7th, the highest natural extension replaces the 7 (C9, Cm11, Cmaj13).
    // Without one, extensions are "add"s (Cadd9, Cmadd11), and 6 + 9 is "6/9".
    let top = ext.natural.last().filter(|_| has7).map_or("7".to_string(), |n| n.to_string());
    let mut adds = if has7 { vec![] } else { ext.natural.clone() };
    let six_nine = seventh == Six && adds.first() == Some(&9);
    if six_nine {
        adds.remove(0);
    }

    let mut altered = vec![];
    let core = match (third, fifth, seventh) {
        (Min, Flat5, Dim7) => "dim7".to_string(),
        (Min, Flat5, Dom7) => format!("m{top}♭5"),
        (Min, Flat5, No7) => "dim".to_string(),
        (Maj, Flat5, Dom7) => format!("{top}♭5"), // a chord type, so C7♭5♭9 ties F#7♯11 (same notes)
        (Maj, Sharp5, No7) => "aug".to_string(),
        (Maj, Sharp5, Dom7) => format!("{top}♯5"),
        (Maj, Sharp5, Maj7) => format!("maj{top}♯5"),
        _ => {
            if fifth == Flat5 {
                altered.push("♭5");
            }
            if fifth == Sharp5 {
                altered.push("♯5");
            }
            let quality = if third == Min { "m" } else { "" };
            let seventh = match seventh {
                Dom7 => top,
                Maj7 if third == Min => format!("(maj{top})"),
                Maj7 => format!("maj{top}"),
                Six if six_nine => "6/9".into(),
                Six => "6".into(),
                _ => String::new(),
            };
            let sus = match third {
                Sus2 => "sus2",
                Sus4 => "sus4",
                _ => "",
            };
            format!("{quality}{seventh}{sus}")
        }
    };

    let adds: String = adds.iter().map(|n| format!("add{n}")).collect();
    let complexity = 2 * (altered.len() + ext.altered.len()) + ext.natural.len() + usize::from(fifth == Sharp5);
    let rank = (!(has_third || sus), fifth == No5, sus, complexity);
    Some((format!("{core}{adds}{}{}", altered.concat(), ext.altered.concat()), rank))
}

#[cfg(test)]
mod tests {
    use super::describe;

    fn d(notes: &[u8]) -> Option<String> {
        describe(notes)
    }
    fn s(name: &str) -> Option<String> {
        Some(name.to_string())
    }

    #[test]
    fn nothing_for_silence_single_notes_and_octaves() {
        assert_eq!(d(&[]), None);
        assert_eq!(d(&[60]), None);
        assert_eq!(d(&[48, 60, 72]), None);
    }

    #[test]
    fn two_notes_only_name_a_power_chord() {
        assert_eq!(d(&[60, 67]), s("C5"));
        assert_eq!(d(&[42, 61, 73]), s("F#5"));
        assert_eq!(d(&[55, 60]), s("C5")); // G3 C4: close inversion, no slash
        assert_eq!(d(&[43, 60]), s("C5/G")); // G2 C4: bass stands apart
        assert_eq!(d(&[60, 64]), None);
        assert_eq!(d(&[60, 66]), None);
    }

    #[test]
    fn triads_and_sevenths() {
        assert_eq!(d(&[60, 64, 67]), s("C"));
        assert_eq!(d(&[60, 63, 67]), s("Cm"));
        assert_eq!(d(&[60, 63, 66]), s("Cdim"));
        assert_eq!(d(&[60, 64, 68]), s("Caug"));
        assert_eq!(d(&[60, 65, 67]), s("Csus4"));
        assert_eq!(d(&[60, 62, 67]), s("Csus2"));
        assert_eq!(d(&[60, 64, 67, 70]), s("C7"));
        assert_eq!(d(&[60, 64, 67, 71]), s("Cmaj7"));
        assert_eq!(d(&[60, 63, 67, 70]), s("Cm7"));
        assert_eq!(d(&[60, 64, 67, 69]), s("C6"));
        assert_eq!(d(&[60, 63, 67, 69]), s("Cm6"));
        assert_eq!(d(&[60, 63, 67, 71]), s("Cm(maj7)"));
        assert_eq!(d(&[60, 65, 67, 70]), s("C7sus4"));
        assert_eq!(d(&[59, 62, 65, 68]), s("Bdim7"));
        assert_eq!(d(&[59, 62, 65, 69]), s("Bm7♭5"));
        assert_eq!(d(&[60, 64, 68, 70]), s("C7♯5"));
        assert_eq!(d(&[60, 64, 68, 71]), s("Cmaj7♯5"));
    }

    #[test]
    fn added_notes() {
        assert_eq!(d(&[60, 62, 64, 67]), s("Cadd9"));
        assert_eq!(d(&[60, 62, 63, 67]), s("Cmadd9"));
        assert_eq!(d(&[60, 64, 65, 67]), s("Cadd11"));
        assert_eq!(d(&[60, 64, 67, 69, 74]), s("C6/9"));
    }

    #[test]
    fn extended_chords() {
        assert_eq!(d(&[60, 64, 67, 70, 74]), s("C9"));
        assert_eq!(d(&[60, 64, 67, 71, 74]), s("Cmaj9"));
        assert_eq!(d(&[60, 63, 67, 70, 74]), s("Cm9"));
        assert_eq!(d(&[60, 64, 67, 70, 74, 77]), s("C11"));
        assert_eq!(d(&[60, 63, 67, 70, 74, 77]), s("Cm11"));
        assert_eq!(d(&[60, 64, 67, 70, 74, 81]), s("C13"));
        assert_eq!(d(&[60, 64, 67, 71, 74, 81]), s("Cmaj13"));
        assert_eq!(d(&[60, 65, 67, 70, 74]), s("Gm11")); // C9sus4 is the same notes; Gm11 wins
    }

    #[test]
    fn altered_chords() {
        assert_eq!(d(&[60, 64, 67, 70, 73]), s("C7♭9"));
        assert_eq!(d(&[60, 64, 67, 70, 75]), s("C7♯9"));
        assert_eq!(d(&[60, 64, 67, 70, 78]), s("C7♯11"));
        assert_eq!(d(&[60, 64, 67, 70, 80]), s("C7♭13"));
        assert_eq!(d(&[60, 64, 66, 70, 73]), s("C7♭5♭9")); // same notes as F#7♯11
        assert_eq!(d(&[66, 70, 72, 73, 76]), s("F#7♯11")); // ...so the lowest note decides
        assert_eq!(d(&[60, 64, 67, 70, 73, 81]), s("C13♭9"));
    }

    #[test]
    fn other_roots_use_sharps() {
        assert_eq!(d(&[61, 65, 68]), s("C#"));
        assert_eq!(d(&[57, 60, 64]), s("Am"));
        assert_eq!(d(&[66, 70, 73, 76]), s("F#7"));
    }

    #[test]
    fn close_inversions_have_no_slash() {
        assert_eq!(d(&[62, 67, 71]), s("G")); // D4 G4 B4
        assert_eq!(d(&[50, 55, 59]), s("G")); // D3 G3 B3
        assert_eq!(d(&[64, 67, 72]), s("C")); // E4 G4 C5
        assert_eq!(d(&[64, 67, 70, 72, 74]), s("C9")); // E G B♭ C D: still C9
    }

    #[test]
    fn a_separate_bass_an_octave_down_is_a_slash_chord() {
        assert_eq!(d(&[50, 62, 67, 71]), s("G/D")); // D3 D4 G4 B4: exactly an octave
        assert_eq!(d(&[50, 67, 71]), s("G/D")); // D3 G4 B4
        assert_eq!(d(&[43, 60, 64]), s("C/G"));
        assert_eq!(d(&[43, 55, 59, 62]), s("G")); // separate bass that is the root: no slash
    }

    #[test]
    fn lowest_note_wins_ties() {
        assert_eq!(d(&[60, 64, 67, 69]), s("C6"));
        assert_eq!(d(&[57, 60, 64, 67]), s("Am7")); // A3 E4 G4 A4 C5 too
        assert_eq!(d(&[57, 60, 63, 67]), s("Am7♭5")); // same notes as Cm6
        assert_eq!(d(&[64, 68, 72]), s("Eaug")); // aug is symmetric
        assert_eq!(d(&[67, 72, 74]), s("Gsus4")); // same notes as Csus2
    }

    #[test]
    fn nothing_when_it_isnt_a_chord() {
        assert_eq!(d(&[60, 61, 62]), None);
        assert_eq!(d(&[60, 64, 67, 70, 71]), None); // 7 and maj7 together
    }
}
