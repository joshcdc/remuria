<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { SvelteSet } from "svelte/reactivity";
  import Piano from "$lib/Piano.svelte";
  import * as synth from "$lib/synth";

  const held = new SvelteSet<number>(); // keys physically down
  const sustained = new SvelteSet<number>(); // released while the pedal is down: still sounding
  let pedal = false;
  let heard = $state<number[]>([]); // notes the microphone hears
  const sounding = $derived(new Set([...held, ...sustained, ...heard]));

  function press(note: number, velocity: number, audible: boolean) {
    sustained.delete(note);
    held.add(note);
    if (audible) synth.noteOn(note, velocity);
  }

  function release(note: number) {
    held.delete(note);
    if (pedal) sustained.add(note);
    else synth.noteOff(note);
  }

  function setPedal(down: boolean) {
    pedal = down;
    if (down) return;
    for (const note of sustained) synth.noteOff(note);
    sustained.clear();
  }

  // A raw MIDI message: [status, data1, data2]. The low 4 bits of status are the channel, ignored.
  function onMidi([status, note, velocity]: number[], audible: boolean) {
    const type = status & 0xf0;
    if (type === 0x90 && velocity > 0) press(note, velocity, audible);
    else if (type === 0x80 || type === 0x90) release(note); // note on with velocity 0 means off
    else if (type === 0xb0 && note === 64) setPedal(velocity >= 64); // controller 64 = sustain pedal
  }

  // MIDI devices are silent here: they make their own sound.
  let devices = $state<string[]>([]);
  $effect(() => {
    const stop = [
      listen<number[]>("midi", (e) => onMidi(e.payload, false)),
      listen<string[]>("midi-devices", (e) => (devices = e.payload)),
    ];
    return () => stop.forEach((p) => p.then((f) => f()));
  });

  // Microphone: Rust reports the loudest sample ~20x a second.
  let mic = $state<string | null>(null); // name while listening
  let micError = $state("");
  let level = $state(0);
  $effect(() => {
    const stop = [
      listen<number>("audio-level", (e) => (level = e.payload)),
      listen<number[]>("heard-notes", (e) => (heard = e.payload)),
    ];
    return () => stop.forEach((p) => p.then((f) => f()));
  });

  async function toggleMic() {
    micError = "";
    if (mic) {
      await invoke("stop_listening");
      mic = null;
      level = 0;
      heard = [];
      return;
    }
    try {
      mic = await invoke<string>("start_listening");
    } catch (err) {
      micError = String(err);
    }
  }

  // Ears hear loudness on a log scale, so show decibels: -60 dB (quiet) to 0 dB (max) across the bar.
  const meter = $derived(Math.max(0, 1 + (20 * Math.log10(level || 1e-6)) / 60));

  // MIDI file playback: Rust turns the file into [ms, message] pairs; we replay them on time.
  let song = $state.raw<[number, number[]][]>([]);
  let songName = $state("");
  let playing = $state(false);
  let pos = 0; // ms into the song
  let next = 0; // index of the next event to play
  let startedAt = 0;
  let frame = 0;

  async function open(e: Event) {
    const file = (e.target as HTMLInputElement).files?.[0];
    if (!file) return;
    stop();
    try {
      const bytes = Array.from(new Uint8Array(await file.arrayBuffer()));
      song = await invoke("parse_midi", { bytes });
      songName = file.name;
    } catch (err) {
      song = [];
      songName = `Couldn't read ${file.name}: ${err}`;
    }
  }

  function tick() {
    const now = performance.now() - startedAt;
    while (next < song.length && song[next][0] <= now) onMidi(song[next++][1], true);
    if (next < song.length) frame = requestAnimationFrame(tick);
    else stop();
  }

  function play() {
    if (playing || !song.length) return;
    startedAt = performance.now() - pos;
    playing = true;
    frame = requestAnimationFrame(tick);
  }

  // shortcut: notes held across a pause don't resume until their next Note On; fine for checking chords.
  function pause() {
    if (!playing) return;
    cancelAnimationFrame(frame);
    pos = performance.now() - startedAt;
    playing = false;
    releaseAll();
  }

  function stop() {
    cancelAnimationFrame(frame);
    playing = false;
    pos = next = 0;
    releaseAll();
  }

  function releaseAll() {
    setPedal(false);
    for (const note of [...held]) release(note);
  }

  // Ask the Rust chord engine to name whatever is sounding.
  let label = $state<string | null>(null);
  let asked = 0;
  $effect(() => {
    const id = ++asked;
    invoke<string | null>("describe", { notes: [...sounding] }).then((r) => {
      if (id === asked) label = r; // ignore answers that arrive out of order
    });
  });
  // Computer keyboard, two rows (by physical key, so Shift can't change them):
  // Q 2 W 3 E R 5 T 6 Y 7 U I = C3–C4, Z S X D C V G B H N J M , = C4–C5
  const KEYS: Record<string, number> = { KeyI: 60, Comma: 72 };
  [..."Q2W3ER5T6Y7U"].forEach((c, i) => (KEYS[/\d/.test(c) ? `Digit${c}` : `Key${c}`] = 48 + i));
  [..."ZSXDCVGBHNJM"].forEach((c, i) => (KEYS[`Key${c}`] = 60 + i));
  const down = new Set<string>();

  function onkeydown(e: KeyboardEvent) {
    if (e.repeat || e.ctrlKey || e.metaKey || e.altKey) return;
    const note = KEYS[e.code];
    if (note === undefined || down.has(e.code)) return;
    down.add(e.code);
    press(note, 100, true);
  }

  function onkeyup(e: KeyboardEvent) {
    if (!down.delete(e.code)) return;
    release(KEYS[e.code]);
  }

  // Keyup never arrives if the window loses focus mid-press.
  function onblur() {
    for (const code of down) release(KEYS[code]);
    down.clear();
  }
</script>

<svelte:window {onkeydown} {onkeyup} {onblur} />

<main>
  <header>
    <div class="chord">{label ?? " "}</div>
  </header>
  <footer>
    <span>Keys Q–I: C3–C4 · Z–, : C4–C5</span>
    <span class="file">
      <label class="button">Open MIDI file<input type="file" accept=".mid,.midi" onchange={open} hidden /></label>
      <button onclick={playing ? pause : play} disabled={!song.length}>{playing ? "Pause" : "Play"}</button>
      <button onclick={stop} disabled={!song.length}>Stop</button>
      {songName}
    </span>
    <span class="file">
      <button onclick={toggleMic}>{mic ? "Stop listening" : "Listen"}</button>
      <span class="meter"><span style="width: {meter * 100}%" class:clip={level >= 0.99}></span></span>
      {mic ?? micError}
    </span>
    <span class:on={devices.length > 0}>{devices.length ? `MIDI: ${devices.join(", ")}` : "No MIDI device"}</span>
  </footer>
  <div class="piano"><Piano lit={sounding} /></div>
</main>

<style>
  :global(body) {
    margin: 0;
    background: #101014;
    color: #e8e8ec;
    font-family: system-ui, sans-serif;
    user-select: none;
  }
  main {
    height: 100vh;
    display: flex;
    flex-direction: column;
  }
  header {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
  }
  .chord {
    font-size: 96px;
    font-weight: 600;
  }
  footer {
    display: flex;
    justify-content: space-between;
    padding: 6px 12px;
    font-size: 13px;
    color: #888;
  }
  .file {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  button,
  .button {
    font: inherit;
    color: #e8e8ec;
    background: #24242c;
    border: 1px solid #3a3a46;
    border-radius: 4px;
    padding: 2px 10px;
    cursor: pointer;
  }
  button:disabled {
    opacity: 0.4;
    cursor: default;
  }
  .meter {
    width: 120px;
    height: 8px;
    background: #24242c;
    border-radius: 4px;
    overflow: hidden;
  }
  .meter span {
    display: block;
    height: 100%;
    background: #5fd38a;
    transition: width 50ms linear;
  }
  .meter .clip {
    background: #ff6b6b;
  }
  .on {
    color: #7cc4ff;
  }
  .piano {
    height: 34vh;
    padding: 0 8px 8px;
  }
</style>
