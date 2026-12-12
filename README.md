# remuria

A desktop music tool that shows the chord you're playing, live, from a MIDI keyboard or a microphone.

Built with [Tauri 2](https://tauri.app) (Rust backend, Svelte + TypeScript UI). Windows first.

## Run it

Needs [Rust](https://rustup.rs), [Node.js](https://nodejs.org) and the
[Tauri prerequisites](https://tauri.app/start/prerequisites/) for your OS.

```
npm install
npm run tauri dev
```

## Roadmap

Phase 1
- [x] M0 Project setup
- [x] M1 On-screen 88-key keyboard, computer-keyboard input, temporary synth
- [x] M2 Chord and interval detection
- [x] M3 MIDI keyboard input
- [x] M4 MIDI file playback
- [x] M5 Sustain pedal

Phase 2: transcribing audio
- [x] A1 Microphone input and level meter
- [x] A2 Live notes and chords from the microphone (Basic Pitch)

Later: recording and MIDI export, key-aware spelling and chord substitutions,
transcribing piano from a microphone.

## Learn

`docs/learn/` explains the music and sound ideas behind each part of the app.

## License

MIT. The note model `src-tauri/models/nmp.onnx` is Spotify's
[Basic Pitch](https://github.com/spotify/basic-pitch), Apache-2.0.
