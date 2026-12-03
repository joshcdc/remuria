//! Turns a .mid file into a timed list of note and pedal messages for playback.

use midly::{MetaMessage, MidiMessage, Smf, Timing, TrackEventKind};

/// Each event is (time in milliseconds, [status, data1, data2]), the same
/// message format a MIDI keyboard sends.
pub fn events(bytes: &[u8]) -> Result<Vec<(f64, [u8; 3])>, String> {
    let smf = Smf::parse(bytes).map_err(|e| e.to_string())?;

    // Tracks store time as gaps ("deltas") in ticks; merge them onto one timeline.
    let mut all = Vec::new();
    for track in &smf.tracks {
        let mut tick = 0u64;
        for ev in track {
            tick += ev.delta.as_int() as u64;
            all.push((tick, ev.kind));
        }
    }
    all.sort_by_key(|(tick, _)| *tick); // stable, so same-tick events keep their order

    let mut out = Vec::new();
    let (mut ms, mut last_tick, mut us_per_beat) = (0.0, 0u64, 500_000.0); // default tempo: 120 bpm
    for (tick, kind) in all {
        let ticks = (tick - last_tick) as f64;
        last_tick = tick;
        ms += match smf.header.timing {
            Timing::Metrical(per_beat) => ticks * us_per_beat / 1000.0 / per_beat.as_int() as f64,
            Timing::Timecode(fps, per_frame) => ticks * 1000.0 / (fps.as_f32() as f64 * per_frame as f64),
        };
        match kind {
            TrackEventKind::Meta(MetaMessage::Tempo(t)) => us_per_beat = t.as_int() as f64,
            // Channel 10 (index 9) is drums by convention: not part of any chord.
            TrackEventKind::Midi { channel, message } if channel.as_int() != 9 => {
                let ch = channel.as_int();
                out.push((ms, match message {
                    MidiMessage::NoteOn { key, vel } => [0x90 | ch, key.as_int(), vel.as_int()],
                    MidiMessage::NoteOff { key, .. } => [0x80 | ch, key.as_int(), 0],
                    MidiMessage::Controller { controller, value } if controller.as_int() == 64 => {
                        [0xB0 | ch, 64, value.as_int()]
                    }
                    _ => continue,
                }));
            }
            _ => {}
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::events;
    use midly::num::{u15, u24, u28, u4, u7};
    use midly::{Format, Header, MetaMessage, MidiMessage, Smf, Timing, TrackEvent, TrackEventKind};

    fn ev(delta: u32, kind: TrackEventKind<'static>) -> TrackEvent<'static> {
        TrackEvent { delta: u28::new(delta), kind }
    }
    fn midi(channel: u8, message: MidiMessage) -> TrackEventKind<'static> {
        TrackEventKind::Midi { channel: u4::new(channel), message }
    }

    #[test]
    fn converts_ticks_to_ms_with_tempo_and_skips_drums() {
        let mut smf = Smf::new(Header::new(Format::Parallel, Timing::Metrical(u15::new(480))));
        smf.tracks.push(vec![
            ev(0, TrackEventKind::Meta(MetaMessage::Tempo(u24::new(1_000_000)))), // 60 bpm: 1 beat = 1 s
            ev(480, midi(0, MidiMessage::NoteOn { key: u7::new(60), vel: u7::new(100) })),
            ev(0, midi(9, MidiMessage::NoteOn { key: u7::new(36), vel: u7::new(100) })),
            ev(240, midi(0, MidiMessage::Controller { controller: u7::new(64), value: u7::new(127) })),
            ev(0, TrackEventKind::Meta(MetaMessage::Tempo(u24::new(500_000)))), // now 120 bpm
            ev(480, midi(1, MidiMessage::NoteOff { key: u7::new(60), vel: u7::new(40) })),
        ]);
        let mut bytes = Vec::new();
        smf.write_std(&mut bytes).unwrap();

        assert_eq!(
            events(&bytes).unwrap(),
            vec![(1000.0, [0x90, 60, 100]), (1500.0, [0xB0, 64, 127]), (2000.0, [0x81, 60, 0])]
        );
    }

    #[test]
    fn rejects_files_that_are_not_midi() {
        assert!(events(b"not a midi file").is_err());
    }
}
