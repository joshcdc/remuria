// Temporary synth so computer keys and MIDI files are audible. To be removed later.
const ctx = new AudioContext();
const voices = new Map<number, { osc: OscillatorNode; gain: GainNode }>();

export const frequency = (note: number) => 440 * 2 ** ((note - 69) / 12);

export function noteOn(note: number, velocity = 100) {
  if (ctx.state !== "running") ctx.resume();
  noteOff(note);
  const osc = ctx.createOscillator();
  const gain = ctx.createGain();
  const t = ctx.currentTime;
  osc.type = "triangle";
  osc.frequency.value = frequency(note);
  gain.gain.setValueAtTime(0, t);
  gain.gain.linearRampToValueAtTime((0.2 * velocity) / 127, t + 0.005); // fast attack, like a hammer
  gain.gain.setTargetAtTime(0, t + 0.005, 1.5); // slow fade, like a piano string
  osc.connect(gain).connect(ctx.destination);
  osc.start(t);
  voices.set(note, { osc, gain });
}

export function noteOff(note: number) {
  const v = voices.get(note);
  if (!v) return;
  voices.delete(note);
  const t = ctx.currentTime;
  v.gain.gain.cancelAndHoldAtTime(t);
  v.gain.gain.setTargetAtTime(0, t, 0.05);
  v.osc.stop(t + 0.3);
}
