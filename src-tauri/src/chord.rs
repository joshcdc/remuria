//! Names the chord being played. Octaves are ignored. A slash bass (G/D) is
//! shown only when the lowest note stands apart: an octave or more below the next note.

const NAMES: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];

/// Chord shapes as semitones above the root.
const CHORDS: [(&str, &[u8]); 11] = [
    ("5", &[0, 7]), // "power chord": root + 5th, the only two-note shape shown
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
    let mut sorted = notes.to_vec();
    sorted.sort();
    let lowest = *sorted.first()?;
    let bass = lowest % 12;
    let bass_apart = sorted.get(1).is_some_and(|&next| next - lowest >= 12);

    // Bitmask of the 12 pitch classes present.
    let set: u16 = notes.iter().fold(0, |s, n| s | 1 << (n % 12));
    let present = |pc: u8| set & 1 << pc != 0;

    // Try the lowest note as root first, so it wins ambiguous sets (C6 over Am7).
    let roots = std::iter::once(bass).chain((0..12).filter(|&pc| pc != bass && present(pc)));
    for root in roots {
        // The same set, measured as semitones above this root.
        let shape = (0..12).filter(|&i| present((root + i) % 12)).collect::<Vec<u8>>();
        if let Some((suffix, _)) = CHORDS.iter().find(|(_, s)| *s == shape.as_slice()) {
            let name = format!("{}{}", NAMES[root as usize], suffix);
            return Some(if root != bass && bass_apart { format!("{}/{}", name, NAMES[bass as usize]) } else { name });
        }
    }
    None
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
        assert_eq!(d(&[60, 64]), None); // other intervals show nothing
        assert_eq!(d(&[60, 66]), None);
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
    fn close_inversions_have_no_slash() {
        assert_eq!(d(&[62, 67, 71]), s("G")); // D4 G4 B4
        assert_eq!(d(&[50, 55, 59]), s("G")); // D3 G3 B3
        assert_eq!(d(&[64, 67, 72]), s("C")); // E4 G4 C5
    }

    #[test]
    fn a_separate_bass_an_octave_down_is_a_slash_chord() {
        assert_eq!(d(&[50, 62, 67, 71]), s("G/D")); // D3 D4 G4 B4: exactly an octave
        assert_eq!(d(&[50, 67, 71]), s("G/D")); // D3 G4 B4
        assert_eq!(d(&[43, 60, 64]), s("C/G"));
        assert_eq!(d(&[43, 55, 59, 62]), s("G")); // separate bass that is the root: no slash
    }

    #[test]
    fn lowest_note_wins_ambiguous_sets() {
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
    fn sus2_reads_as_sus4_on_another_root() {
        assert_eq!(d(&[60, 62, 67]), s("Gsus4")); // C D G = Csus2 = Gsus4 inverted
    }
}
