<script lang="ts">
  import ContentToggle from "./lib/ContentToggle.svelte";
  import ShaderCanvas from "./lib/ShaderCanvas.svelte";
  import Hero from "./Sections/Hero.svelte";
  import Projects from "./Sections/Projects.svelte";

  let hidden = $state(false);
</script>

<ShaderCanvas />
<main id="content" class:hidden inert={hidden}>
  <Hero />
  <Projects />
</main>
<ContentToggle bind:hidden />
