//! Names what is being played. Octaves are ignored; the lowest note is the bass.
//! 1 letter name: nothing. 2: the interval from the bass up. 3+: a chord, or nothing.

const NAMES: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];

const INTERVALS: [&str; 12] = [
    "unison", "minor 2nd", "major 2nd", "minor 3rd", "major 3rd", "perfect 4th",
    "tritone", "perfect 5th", "minor 6th", "major 6th", "minor 7th", "major 7th",
];

/// Chord shapes as semitones above the root.
const CHORDS: [(&str, &[u8]); 10] = [
    ("", &[0, 4, 7]),
    ("m", &[0, 3, 7]),
    ("dim", &[0, 3, 6]),
    ("aug", &[0, 4, 8]),
    ("sus4", &[0, 5, 7]),
    ("7", &[0, 4, 7, 10]),
    ("maj7", &[0, 4, 7, 11]),
    ("m7", &[0, 3, 7, 10]),
    ("6", &[0, 4, 7, 9]),
    ("add9", &[0, 2, 4, 7]),
];

/// `notes` are MIDI note numbers (60 = middle C), in any order.
pub fn describe(notes: &[u8]) -> Option<String> {
    let bass = notes.iter().min()? % 12;
    // Bitmask of the 12 pitch classes present.
    let set: u16 = notes.iter().fold(0, |s, n| s | 1 << (n % 12));
    let present = |pc: u8| set & 1 << pc != 0;

    match set.count_ones() {
        0 | 1 => None,
        2 => {
            let other = (0..12).find(|&pc| pc != bass && present(pc))?;
            let (b, o) = (NAMES[bass as usize], NAMES[other as usize]);
            Some(match (other + 12 - bass) % 12 {
                7 => format!("{b}5"), // root + 5th is a "power chord"
                i => format!("{b}–{o} {}", INTERVALS[i as usize]),
            })
        }
        _ => {
            // Try the bass as root first, so it wins ambiguous sets (C6 over Am7/C).
            let roots = std::iter::once(bass).chain((0..12).filter(|&pc| pc != bass && present(pc)));
            for root in roots {
                // The same set, measured as semitones above this root.
                let shape = (0..12).filter(|&i| present((root + i) % 12)).collect::<Vec<u8>>();
                if let Some((suffix, _)) = CHORDS.iter().find(|(_, s)| *s == shape.as_slice()) {
                    let name = format!("{}{}", NAMES[root as usize], suffix);
                    return Some(if root == bass { name } else { format!("{}/{}", name, NAMES[bass as usize]) });
                }
            }
            None
        }
    }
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
    fn intervals_from_the_bass_up() {
        assert_eq!(d(&[60, 64]), s("C–E major 3rd"));
        assert_eq!(d(&[36, 64]), s("C–E major 3rd")); // octaves apart still counts
        assert_eq!(d(&[40, 60]), s("E–C minor 6th")); // E in the bass: the inverted 3rd
        assert_eq!(d(&[48, 60, 64]), s("C–E major 3rd")); // doubled C collapses
        assert_eq!(d(&[60, 66]), s("C–F# tritone"));
    }

    #[test]
    fn root_and_fifth_is_a_power_chord() {
        assert_eq!(d(&[60, 67]), s("C5"));
        assert_eq!(d(&[42, 61, 73]), s("F#5"));
        assert_eq!(d(&[55, 60]), s("G–C perfect 4th")); // G below C is a 4th, not a 5th
    }

    #[test]
    fn every_chord_shape() {
        assert_eq!(d(&[60, 64, 67]), s("C"));
        assert_eq!(d(&[60, 63, 67]), s("Cm"));
        assert_eq!(d(&[60, 63, 66]), s("Cdim"));
        assert_eq!(d(&[60, 64, 68]), s("Caug"));
        assert_eq!(d(&[60, 65, 67]), s("Csus4"));
        assert_eq!(d(&[60, 64, 67, 70]), s("C7"));
        assert_eq!(d(&[60, 64, 67, 71]), s("Cmaj7"));
        assert_eq!(d(&[60, 63, 67, 70]), s("Cm7"));
        assert_eq!(d(&[60, 64, 67, 69]), s("C6"));
        assert_eq!(d(&[60, 62, 64, 67]), s("Cadd9"));
    }

    #[test]
    fn other_roots_use_sharps() {
        assert_eq!(d(&[61, 65, 68]), s("C#"));
        assert_eq!(d(&[57, 60, 64]), s("Am"));
        assert_eq!(d(&[66, 70, 73, 76]), s("F#7"));
    }

    #[test]
    fn inversions_are_slash_chords() {
        assert_eq!(d(&[64, 67, 72]), s("C/E"));
        assert_eq!(d(&[43, 60, 64]), s("C/G"));
        assert_eq!(d(&[40, 55, 60, 64]), s("C/E")); // spread voicing, doubled E
    }

    #[test]
    fn bass_note_wins_ambiguous_sets() {
        assert_eq!(d(&[60, 64, 67, 69]), s("C6"));
        assert_eq!(d(&[57, 60, 64, 67]), s("Am7"));
        assert_eq!(d(&[64, 68, 72]), s("Eaug")); // aug is symmetric
    }

    #[test]
    fn nothing_when_no_shape_matches() {
        assert_eq!(d(&[60, 61, 62]), None);
        assert_eq!(d(&[60, 64, 67, 71, 74]), None); // Cmaj9 is not in the list yet
    }

    #[test]
    fn sus2_reads_as_an_inverted_sus4() {
        assert_eq!(d(&[60, 62, 67]), s("Gsus4/C")); // C D G = Csus2 = Gsus4 over C
    }
}
