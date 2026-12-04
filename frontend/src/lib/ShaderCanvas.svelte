<script lang="ts">
  import { onMount } from "svelte";
  import init, { start } from "./shader-pkg/shader.js";

  let canvas: HTMLCanvasElement;
  let error = $state<string | null>(null);

  onMount(async () => {
    try {
      await init();
      start(canvas);
    } catch (e) {
      console.error("wgpu canvas failed to start:", e);
      error = String(e);
    }
  });
</script>

<canvas bind:this={canvas}></canvas>
{#if error}
  <p class="error">Renderer failed to start: {error}</p>
{/if}

<style lang="scss">
  canvas {
    z-index: -1;
    display: block;
    border: 1px solid var(--border);
    border-radius: 8px;
    box-shadow: var(--shadow);
    box-sizing: border-box;
    position: fixed;
    inset: 0;
    width: 100%;
    height: 100lvh;
  }

  .error {
    color: var(--text);
    font-size: 0.85em;
  }
</style>
