//! The extensions engine: names the notes left over once the core chord
//! (3rd, 5th, 7th) has been read. Works for any combination, so nothing is
//! listed chord by chord.

pub struct Extensions {
    /// Natural extensions present, ascending: 9, 11, 13.
    pub natural: Vec<u8>,
    /// Altered extensions present, ascending: ♭9, ♯9, ♯11, ♭13.
    pub altered: Vec<&'static str>,
}

/// `left` is a bitmask of semitones above the root (bit 1 = a semitone up)
/// that the core chord didn't explain. Returns None if a note can't be an extension.
pub fn read(left: u16) -> Option<Extensions> {
    let mut e = Extensions { natural: vec![], altered: vec![] };
    for i in (1..12).filter(|i| left & 1 << i != 0) {
        match i {
            1 => e.altered.push("♭9"),
            2 => e.natural.push(9),
            3 => e.altered.push("♯9"), // only left over when a major 3rd is also there
            5 => e.natural.push(11),
            6 => e.altered.push("♯11"), // only left over when the 5th is already taken
            8 => e.altered.push("♭13"),
            9 => e.natural.push(13), // only left over when there's a 7th (otherwise it's the 6)
            _ => return None,        // e.g. a 7 and a maj7 together
        }
    }
    Some(e)
}

#[cfg(test)]
mod tests {
    use super::read;

    #[test]
    fn names_each_leftover_semitone() {
        let e = read(1 << 1 | 1 << 2 | 1 << 3 | 1 << 5 | 1 << 6 | 1 << 8 | 1 << 9).unwrap();
        assert_eq!(e.natural, vec![9, 11, 13]);
        assert_eq!(e.altered, vec!["♭9", "♯9", "♯11", "♭13"]);
    }

    #[test]
    fn nothing_left_is_no_extensions() {
        let e = read(0).unwrap();
        assert!(e.natural.is_empty() && e.altered.is_empty());
    }

    #[test]
    fn a_leftover_seventh_is_not_an_extension() {
        assert!(read(1 << 11).is_none());
    }
}
