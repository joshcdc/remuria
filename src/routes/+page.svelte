<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { SvelteSet } from "svelte/reactivity";
  import Piano from "$lib/Piano.svelte";
  import * as synth from "$lib/synth";

  const held = new SvelteSet<number>();

  function press(note: number, velocity: number, audible: boolean) {
    held.add(note);
    if (audible) synth.noteOn(note, velocity);
  }

  function release(note: number) {
    held.delete(note);
    synth.noteOff(note);
  }

  // A raw MIDI message: [status, note, velocity]. The low 4 bits of status are the channel, ignored.
  function onMidi([status, note, velocity]: number[], audible: boolean) {
    const type = status & 0xf0;
    if (type === 0x90 && velocity > 0) press(note, velocity, audible);
    else if (type === 0x80 || type === 0x90) release(note); // note on with velocity 0 means off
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

  // Ask the Rust chord engine to name whatever is sounding.
  let label = $state<string | null>(null);
  let asked = 0;
  $effect(() => {
    const id = ++asked;
    invoke<string | null>("describe", { notes: [...held] }).then((r) => {
      if (id === asked) label = r; // ignore answers that arrive out of order
    });
  });
  const isInterval = $derived(label?.includes(" ")); // chord names never contain spaces

  // Computer keyboard, DAW layout: A=C, W=C#, S=D ... K=C, O=C#, L=D, P=D#, ;=E
  const KEYS = "awsedftgyhujkolp;";
  let octave = $state(60); // note that the A key plays (C4)
  const down = new Map<string, number>(); // key -> note it started, so octave shifts don't strand notes

  function onkeydown(e: KeyboardEvent) {
    if (e.repeat || e.ctrlKey || e.metaKey || e.altKey) return;
    const k = e.key.toLowerCase();
    if (k === "z") octave = Math.max(24, octave - 12);
    if (k === "x") octave = Math.min(84, octave + 12);
    const i = KEYS.indexOf(k);
    if (i < 0 || down.has(k) || octave + i > 108) return;
    down.set(k, octave + i);
    press(octave + i, 100, true);
  }

  function onkeyup(e: KeyboardEvent) {
    const k = e.key.toLowerCase();
    const note = down.get(k);
    if (note === undefined) return;
    down.delete(k);
    release(note);
  }

  // Keyup never arrives if the window loses focus mid-press.
  function onblur() {
    for (const note of down.values()) release(note);
    down.clear();
  }
</script>

<svelte:window {onkeydown} {onkeyup} {onblur} />

<main>
  <header>
    <div class="chord">{label && !isInterval ? label : " "}</div>
    <div class="interval">{label && isInterval ? label : " "}</div>
  </header>
  <footer>
    <span>Keys A–; play from C{octave / 12 - 1} · Z / X octave</span>
    <span class:on={devices.length > 0}>{devices.length ? `MIDI: ${devices.join(", ")}` : "No MIDI device"}</span>
  </footer>
  <div class="piano"><Piano lit={held} /></div>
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
  .interval {
    font-size: 28px;
    color: #9aa;
  }
  footer {
    display: flex;
    justify-content: space-between;
    padding: 6px 12px;
    font-size: 13px;
    color: #888;
  }
  .on {
    color: #7cc4ff;
  }
  .piano {
    height: 34vh;
    padding: 0 8px 8px;
  }
</style>
