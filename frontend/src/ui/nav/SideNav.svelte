<style>
  .container {
    height: 100%;

    position: relative;
  }

  .nav {
    z-index: 100;

    height: 100%;
    width: 13rem;

    display: grid;
    grid-template-rows: 1fr auto;
    grid-template-areas: 'nav' 'version';

    background-color: var(--foreground);
    box-shadow: var(--elevation-2);
  }

  .nav.open {
    transform: translateX(0);

    transition: transform 50ms linear;
  }

  h2 {
    margin: 0;
    padding: 1rem;
  }

  .nav nav {
    grid-area: nav;
  }

  .version-wrapper {
    grid-area: version;
    padding: 2rem;
  }

  .separator {
    border-bottom: 1px solid var(--separator-1);
    margin-bottom: 1rem;
    width: 80%;
    margin-left: 10%;
  }

  @media (--small-viewport) {
    h2,
    .separator {
      display: none;
    }

    .nav {
      position: fixed;
      height: calc(100% - 3.5rem);
      transform: translateX(-13rem);

      transition: transform 50ms linear;
    }
  }
</style>

<script lang="ts">
  import Version from './Version.svelte'

  export let open
</script>

<div class="container">
  <div class="nav" class:open="{open}">
    <nav>
      <h2>Inkheart</h2>
      <div class="separator"></div>
      <slot />
    </nav>
    <div class="version-wrapper">
      <Version></Version>
    </div>
  </div>
</div>
