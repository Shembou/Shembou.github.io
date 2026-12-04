<script lang="ts">
  type Project = {
    name: string;
    url: string;
  };

  const projects: Project[] = [
    {
      name: "Wadep",
      url: "https://wadep.pl/",
    },
    {
      name: "Sadzonki P9",
      url: "https://www.sadzonkiwp9.pl/",
    },
    {
      name: "Box Please",
      url: "https://boxplease.pl/",
    },
    {
      name: "BoxFlow",
      url: "https://boxflow.boxplease.pl/",
    },
    {
      name: "BoxFlow - app",
      url: "https://play.google.com/store/apps/details?id=pl.boxplease.wizytownik&hl=pl",
    },
    {
      name: "JD Solutions",
      url: "https://www.jdsolutions.pl",
    },
    {
      name: "Poradnia Psychologiczno-Pedagogiczna",
      url: "https://poradniapsychologiczna-lublin.pl/",
    },
    {
      name: "Delikatna.bio",
      url: "https://delikatna.bio/",
    },
    {
      name: "Kryptonum",
      url: "https://kryptonum.eu/pl",
    },
  ];

  const host = (url: string) => new URL(url).hostname.replace(/^www\./, "");
</script>

<section class="projects">
  <h2>Projects</h2>
  <ul>
    {#each projects as project (project.url)}
      <li>
        <a href={project.url} target="_blank" rel="noreferrer">
          <span class="host">{project.name}</span>
        </a>
      </li>
    {/each}
  </ul>
</section>

<style>
  .projects {
    width: min(1000px, 100%);
  }

  h2 {
    margin-bottom: 20px;
  }

  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    grid-template-columns: 1fr;
    gap: 16px;
  }

  a {
    height: 100%;
    box-sizing: border-box;
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 20px;
    text-align: left;
    text-decoration: none;
    color: var(--text);
    border-radius: 10px;
    background: var(--card-bg);
    border: 1px solid var(--card-border);
    backdrop-filter: blur(8px);
    transition:
      border-color 0.2s,
      background 0.2s,
      transform 0.2s;
    span {
      text-align: center;
    }

    &:hover {
      border-color: var(--accent-border);
      background: var(--card-bg-hover);
      transform: translateY(-2px);
    }
    &:focus-visible {
      outline: 2px solid var(--accent);
      outline-offset: 2px;
    }
  }

  .host {
    color: var(--text-h);
    font-family: var(--mono);
    font-size: 14px;
  }
</style>
