<script lang="ts">
  const GITHUB_URL = "https://github.com/Shembou";
</script>

<header class="hero">
  <h1>Shembou</h1>
  <a class="github" href={GITHUB_URL} target="_blank" rel="noreferrer">
    <svg class="icon" role="presentation" aria-hidden="true">
      <!-- BASE_URL so this still resolves when the site lives under /portfolio/. -->
      <use href="{import.meta.env.BASE_URL}icons.svg#github-icon"></use>
    </svg>
    GitHub
  </a>
</header>

<style>
  .hero {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 20px;
  }

  h1 {
    margin: 0;
  }

  .github {
    display: inline-flex;
    align-items: center;
    gap: 10px;
    padding: 10px 20px;
    border-radius: 8px;
    color: var(--text-h);
    text-decoration: none;
    background: var(--card-bg);
    border: 1px solid var(--card-border);
    backdrop-filter: blur(8px);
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

  .icon {
    width: 20px;
    height: 20px;
    filter: invert(1) brightness(2);
  }
</style>
