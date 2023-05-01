<style>
  @import '../../media-queries.css';

  .container {
    height: 100vh;
    width: 13rem;
    position: relative;

    z-index: 100;
  }

  .nav {
    background-color: var(--foreground);
    height: 100%;
    width: 13rem;

    position: fixed;

    box-shadow: var(--elevation-2);
  }

  .nav.open {
    display: block;
    transform: translateX(0);

    transition: transform 50ms linear;
  }

  .hamburger {
    position: fixed;
    left: 0;
    top: 0;
    display: flex;
    justify-content: space-between;
    width: 100%;
    height: 5rem;

    background: var(--foreground);
    box-shadow: var(--elevation-2);
  }

  .overlay.show {
    position: fixed;
    top: 0;
    left: 0;
    width: 100vw;
    height: 100%;

    background: black;
    opacity: 0.5;

    z-index: 50;

    display: none;
  }

  h2 {
    margin: 1rem;
  }

  .separator {
    border-bottom: 1px solid var(--separator-1);
    margin-bottom: 1rem;
    width: 80%;
    margin-left: 10%;
  }

  @media (--small-viewport) {
    .nav {
      top: 5rem;
      height: calc(100vh - 5rem);
      transform: translateX(-13rem);

      transition: transform 50ms linear;
    }

    .overlay.show {
      display: block;
    }

    .container {
      width: 100vw;
      height: 5rem;
    }

    h2 {
      display: block;
      margin-right: 2em;
    }
  }
</style>

<script lang="ts">
  import MediaQuery from 'svelte-media-queries'
  import { SCREEN_SIZE } from '../../utils/constants'

  import { Hamburger } from 'svelte-hamburgers'

  let open
</script>

<div class="overlay" class:show="{open}"></div>
<div class="container">
  <MediaQuery query="(max-width: {SCREEN_SIZE.mobile}" let:matches>
    {#if matches}
      <div class="hamburger" class:open="{open}">
        <Hamburger
          bind:open="{open}"
          type="spin"
          --layer-width="3rem"
          --layer-height="0.3rem"
          --color="var(--text-color-light)"
        />
        <h2>Inkheart</h2>
      </div>
      <div class="nav" class:open="{open}">
        <nav>
          <slot />
        </nav>
      </div>
    {:else}
      <div class="nav">
        <nav>
          <h2>Inkheart</h2>
          <div class="separator"></div>
          <slot />
        </nav>
      </div>
    {/if}
  </MediaQuery>
</div>
