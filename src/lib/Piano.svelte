<script lang="ts">
  let { lit }: { lit: Set<number> } = $props();

  // 88 keys: A0 (MIDI 21) to C8 (MIDI 108). Black keys sit on the boundary after a white key.
  const BLACK = [1, 3, 6, 8, 10];
  const keys: { note: number; black: boolean; x: number }[] = [];
  let whites = 0;
  for (let note = 21; note <= 108; note++) {
    const black = BLACK.includes(note % 12);
    keys.push({ note, black, x: black ? whites : whites++ });
  }
  const W = 100 / whites; // white key width, % of the keyboard
</script>

<div class="piano">
  {#each keys as k (k.note)}
    <div
      class={["key", k.black ? "black" : "white", lit.has(k.note) && "lit"]}
      style:left="{k.black ? (k.x - 0.3) * W : k.x * W}%"
      style:width="{k.black ? 0.6 * W : W}%"
    >
      {#if k.note % 12 === 0}<span>C{k.note / 12 - 1}</span>{/if}
    </div>
  {/each}
</div>

<style>
  .piano {
    position: relative;
    height: 100%;
  }
  .key {
    position: absolute;
    top: 0;
    box-sizing: border-box;
    display: flex;
    align-items: flex-end;
    justify-content: center;
    transition: background 60ms;
  }
  .white {
    height: 100%;
    background: #e8e8ec;
    border: 1px solid #222;
    border-radius: 0 0 4px 4px;
  }
  .black {
    height: 62%;
    background: #18181c;
    border-radius: 0 0 3px 3px;
    z-index: 1;
  }
  .white.lit {
    background: #7cc4ff;
    box-shadow: 0 0 16px #7cc4ff inset;
  }
  .black.lit {
    background: #2f8fe0;
    box-shadow: 0 0 12px #7cc4ff;
  }
  span {
    font-size: 10px;
    color: #777;
    padding-bottom: 4px;
  }
</style>
