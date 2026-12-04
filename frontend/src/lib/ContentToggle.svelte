<script lang="ts">
  // `hidden` is two-way bound by the parent: <ContentToggle bind:hidden />
  let { hidden = $bindable(false) }: { hidden?: boolean } = $props();
</script>

<button
  type="button"
  class="toggle"
  aria-pressed={hidden}
  aria-controls="content"
  onclick={() => (hidden = !hidden)}
>
  <svg viewBox="0 0 24 24" aria-hidden="true">
    {#if hidden}
      <path d="M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7S2 12 2 12Z" />
      <circle cx="12" cy="12" r="3" />
    {:else}
      <path
        d="M10.6 5.1A10.6 10.6 0 0 1 12 5c6.5 0 10 7 10 7a17.6 17.6 0 0 1-2.2 3.2"
      />
      <path d="M6.6 6.6C3.7 8.4 2 12 2 12s3.5 7 10 7a9.8 9.8 0 0 0 5.4-1.6" />
      <path d="M9.9 9.9a3 3 0 0 0 4.2 4.2" />
      <path d="M2 2l20 20" />
    {/if}
  </svg>
  {hidden ? "Show" : "Hide"}
</button>

<style>
  .toggle {
    position: fixed;
    left: 50%;
    bottom: max(24px, env(safe-area-inset-bottom));
    transform: translateX(-50%);
    z-index: 10;

    display: inline-flex;
    align-items: center;
    gap: 10px;
    padding: 10px 20px;
    border-radius: 999px;
    font: inherit;
    font-size: 16px;
    color: var(--text-h);
    background: var(--card-bg);
    border: 1px solid var(--card-border);
    backdrop-filter: blur(8px);
    cursor: pointer;
    transition:
      border-color 0.2s,
      background 0.2s;

    &:hover {
      border-color: var(--accent-border);
      background: var(--card-bg-hover);
    }
    &:focus-visible {
      outline: 2px solid var(--accent);
      outline-offset: 2px;
    }
  }

  svg {
    width: 20px;
    height: 20px;
    fill: none;
    stroke: currentColor;
    stroke-width: 2;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
