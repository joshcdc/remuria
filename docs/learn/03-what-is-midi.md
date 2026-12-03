# 03 · What MIDI is

A MIDI keyboard doesn't send sound to the computer. It sends short **messages**
describing what your hands do. Most are 3 bytes (numbers from 0 to 255):

```
[144, 60, 100]   key pressed:  "Note On", middle C, velocity 100
[128, 60,  64]   key released: "Note Off", middle C
[176, 64, 127]   pedal down:   "Control Change", controller 64 (sustain), value 127
```

## The first byte: what happened, and on which channel

The first byte is the **status**. Its top half says the message type, and its
bottom half is the **channel** (0 to 15), which lets one cable carry 16 separate
parts:

| Status (hex) | Status (decimal) | Meaning |
|---|---|---|
| `0x90`–`0x9F` | 144–159 | Note On, channels 1–16 |
| `0x80`–`0x8F` | 128–143 | Note Off, channels 1–16 |
| `0xB0`–`0xBF` | 176–191 | Control Change (pedals, knobs) |

remuria ignores the channel (`status & 0xF0` keeps only the type), so every key
counts toward the chord, even when the CK88 splits the keyboard into zones on
different channels.

## Two quirks

- **Velocity** (the third byte) is how hard you hit the key, 1 to 127. Many
  keyboards never send Note Off. They send **Note On with velocity 0** instead,
  so remuria treats that as a release too.
- Keyboards also send **system messages** many times a second, like timing clock
  and "active sensing" (an "I'm still connected" ping). Their status is 240 or
  higher, and remuria drops them in Rust before they reach the UI.

## Finding devices

`src-tauri/src/midi.rs` checks the list of MIDI inputs once a second, connects
to any new ones, and drops ones that disappeared. That's how a keyboard plugged
in while the app is open gets picked up. Each message is forwarded to the UI,
where `src/routes/+page.svelte` turns it into key presses.

On Windows, a MIDI input can usually be open in only one program at a time. If
another app (a DAW, or VMPK listening to the same port) has the CK88 open,
remuria won't see it until that app lets go.

## Testing without a keyboard

1. Install **loopMIDI** (creates a virtual MIDI cable) and **VMPK** (an on-screen
   piano that sends MIDI).
2. In loopMIDI, add a port (click **+**).
3. In VMPK, open **Edit → MIDI Connections** and set **MIDI OUT** to the loopMIDI
   port.
4. remuria shows **MIDI: loopMIDI Port** within a second. Notes played in VMPK
   now light up remuria's keyboard.
