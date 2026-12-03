# remuria

A desktop music tool that shows the chord you're playing, live, from a MIDI keyboard.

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
- [ ] M1 On-screen 88-key keyboard, computer-keyboard input, temporary synth
- [ ] M2 Chord and interval detection
- [ ] M3 MIDI keyboard input
- [ ] M4 MIDI file playback
- [ ] M5 Sustain pedal

Later: recording and MIDI export, key-aware spelling and chord substitutions,
transcribing piano from a microphone.

## Learn

`docs/learn/` explains the music and sound ideas behind each part of the app.

## License

MIT
