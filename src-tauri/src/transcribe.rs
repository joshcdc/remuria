//! Turns microphone audio into piano-key numbers with Spotify's Basic Pitch model
//! (models/nmp.onnx, Apache-2.0). About 10 times a second it looks at the last 2 seconds
//! of sound and sends the notes it hears to the UI as `heard-notes` events.

use std::collections::VecDeque;
use std::sync::{Mutex, Weak};
use std::time::Duration;
use tauri::{AppHandle, Emitter};
use tract_onnx::prelude::*;

const RATE: f32 = 22050.0; // the model hears at this sample rate
const SAMPLES: usize = 43844; // 2 seconds, minus one hop: the model's fixed input size
const FRAMES: usize = 172; // the model answers in ~11.6 ms frames (256 samples each)
const EDGE: usize = 15; // the newest frames are unreliable (the model can't hear what comes next)
const WINDOW: usize = 43; // ~0.5 s: notes this close together count as one chord (arpeggios)
const THRESHOLD: f32 = 0.35; // how sure the model must be that a note is sounding
const MIN_FRAMES: usize = 3; // ...for at least this many frames, to ignore blips
const SILENCE: f32 = 0.01; // quieter than this (peak) and we hear nothing

type Model = Arc<TypedRunnableModel>;

pub fn load() -> TractResult<Model> {
    let bytes = include_bytes!("../models/nmp.onnx");
    tract_onnx::onnx()
        .model_for_read(&mut &bytes[..])?
        .with_input_fact(0, f32::fact([1, SAMPLES, 1]).into())?
        .into_optimized()?
        .into_runnable()
}

/// Runs until `audio` is dropped (the microphone stopped). `audio` holds mono samples at `rate`.
pub fn run(audio: Weak<Mutex<VecDeque<f32>>>, rate: u32, app: AppHandle) {
    let model = match load() {
        Ok(m) => m,
        Err(e) => return eprintln!("couldn't load the note model: {e}"),
    };
    let mut last = Vec::new();
    while let Some(audio) = audio.upgrade() {
        let samples: Vec<f32> = audio.lock().unwrap().iter().copied().collect();
        drop(audio);
        let notes = hear(&model, &resample(&samples, rate as f32)).unwrap_or_default();
        if notes != last {
            let _ = app.emit("heard-notes", &notes);
            last = notes;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let _ = app.emit("heard-notes", Vec::<u8>::new());
}

/// The last 2 s of `samples`, stretched to 22050 Hz, silence-padded at the start if short.
// shortcut: plain linear interpolation, no anti-alias filter; mic hiss above 11 kHz could fold down.
fn resample(samples: &[f32], rate: f32) -> Vec<f32> {
    let step = rate / RATE;
    let end = samples.len() as f32 - 1.0;
    (0..SAMPLES)
        .map(|i| {
            let pos = end - (SAMPLES - 1 - i) as f32 * step;
            if pos < 0.0 {
                return 0.0;
            }
            let (j, frac) = (pos as usize, pos.fract());
            let next = samples.get(j + 1).copied().unwrap_or(samples[j]);
            samples[j] + (next - samples[j]) * frac
        })
        .collect()
}

/// MIDI note numbers heard in the last ~0.5 s (ending ~0.2 s ago), lowest first.
fn hear(model: &Model, audio: &[f32]) -> TractResult<Vec<u8>> {
    let recent = &audio[audio.len() - (WINDOW + EDGE) * 256..];
    if recent.iter().all(|s| s.abs() < SILENCE) {
        return Ok(Vec::new());
    }
    let input: Tensor = tract_ndarray::Array3::from_shape_vec((1, SAMPLES, 1), audio.to_vec())?.into();
    let out = model.run(tvec!(input.into()))?;
    // Outputs: 0 = onsets, 1 = notes sounding, 2 = finer pitch. Each frame has 88 keys, A0 first.
    let notes = out[1].to_plain_array_view::<f32>()?;
    let frames = FRAMES - EDGE - WINDOW..FRAMES - EDGE;
    Ok((0..88)
        .filter(|&key| frames.clone().filter(|&f| notes[[0, f, key]] >= THRESHOLD).count() >= MIN_FRAMES)
        .map(|key| key as u8 + 21)
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hears_a_c_major_chord() {
        let tone = |t: f32| [261.63f32, 329.63, 392.0].iter().map(|f| 0.2 * (std::f32::consts::TAU * f * t).sin()).sum();
        let mic: Vec<f32> = (0..96000).map(|i| tone(i as f32 / 48000.0)).collect(); // 2 s at 48 kHz
        let model = load().unwrap();
        assert_eq!(hear(&model, &resample(&mic, 48000.0)).unwrap(), vec![60, 64, 67]);
    }

    #[test]
    fn silence_is_nothing() {
        let model = load().unwrap();
        assert!(hear(&model, &resample(&[0.0; 96000], 48000.0)).unwrap().is_empty());
    }
}
