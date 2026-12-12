//! Listens to the default microphone and sends its loudness to the UI as `audio-level`
//! events (0.0 = silence, 1.0 = as loud as it can record), about 20 times a second.
//! It also keeps the last 2 seconds of sound for `transcribe` to listen to.

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, Sample, SizedSample};
use std::collections::VecDeque;
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

// The stream must live on the thread that made it, so we keep a "stop" switch for that thread instead.
static STOP: Mutex<Option<mpsc::Sender<()>>> = Mutex::new(None);

/// Starts listening; returns the microphone's name.
pub fn start(app: AppHandle) -> Result<String, String> {
    stop();
    let (ready_tx, ready_rx) = mpsc::channel();
    let (stop_tx, stop_rx) = mpsc::channel::<()>();
    std::thread::spawn(move || {
        match open(app) {
            Ok((stream, name)) => {
                let _ = ready_tx.send(Ok(name));
                let _ = stop_rx.recv(); // wait until stopped (or the sender is dropped)
                drop(stream);
            }
            Err(e) => {
                let _ = ready_tx.send(Err(e));
            }
        }
    });
    let name = ready_rx.recv().map_err(|e| e.to_string())??;
    *STOP.lock().unwrap() = Some(stop_tx);
    Ok(name)
}

pub fn stop() {
    STOP.lock().unwrap().take(); // dropping the sender ends the listening thread
}

fn open(app: AppHandle) -> Result<(cpal::Stream, String), String> {
    let device = cpal::default_host().default_input_device().ok_or("No microphone found")?;
    let name = device.name().unwrap_or_else(|_| "Microphone".into());
    let config = device.default_input_config().map_err(|e| e.to_string())?;
    let rate = config.sample_rate().0;
    // The stream owns `recent`; when the stream is dropped, transcription sees it gone and stops.
    let recent = Arc::new(Mutex::new(VecDeque::with_capacity(rate as usize * 2 + 1)));
    let (weak, transcriber) = (Arc::downgrade(&recent), app.clone());
    let stream = match config.sample_format() {
        cpal::SampleFormat::F32 => build::<f32>(&device, &config.into(), app, recent),
        cpal::SampleFormat::I16 => build::<i16>(&device, &config.into(), app, recent),
        cpal::SampleFormat::U16 => build::<u16>(&device, &config.into(), app, recent),
        other => return Err(format!("Unsupported microphone format: {other}")),
    }?;
    std::thread::spawn(move || crate::transcribe::run(weak, rate, transcriber));
    stream.play().map_err(|e| e.to_string())?;
    Ok((stream, name))
}

fn build<T: SizedSample>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    app: AppHandle,
    recent: Arc<Mutex<VecDeque<f32>>>,
) -> Result<cpal::Stream, String>
where
    f32: FromSample<T>,
{
    let mut peak = 0f32;
    let mut last = Instant::now();
    let channels = config.channels as usize;
    let keep = config.sample_rate.0 as usize * 2;
    device
        .build_input_stream(
            config,
            move |data: &[T], _| {
                // Loudest sample since the last report.
                for s in data {
                    peak = peak.max(f32::from_sample(*s).abs());
                }
                // Mix the channels down to mono and keep only the last 2 seconds.
                let mut recent = recent.lock().unwrap();
                for frame in data.chunks(channels) {
                    recent.push_back(frame.iter().map(|s| f32::from_sample(*s)).sum::<f32>() / channels as f32);
                }
                let extra = recent.len().saturating_sub(keep);
                recent.drain(..extra);
                if last.elapsed() >= Duration::from_millis(50) {
                    let _ = app.emit("audio-level", peak.min(1.0));
                    peak = 0.0;
                    last = Instant::now();
                }
            },
            |e| eprintln!("microphone error: {e}"),
            None,
        )
        .map_err(|e| e.to_string())
}
