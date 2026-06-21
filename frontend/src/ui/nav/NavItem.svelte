<style>
  .container {
    position: relative;
    width: 100%;
  }

  .container:after {
    content: '';
    display: block;
    padding-bottom: 25%;
  }

  .content {
    position: absolute;
    width: calc(100% - 3rem);
    height: 100%;
    padding-left: 2rem;

    display: flex;
    justify-content: left;
    align-items: center;
  }

  .navitem {
    color: var(--text-color-light);
    font-size: var(--font-lg);
  }

  .navitem:hover {
    color: var(--text-color-default);
  }
</style>

<script lang="ts">
  import { link, Link } from 'svelte-navigator'

  export let path
</script>

<Link to="{path}">
  <div class="container navitem">
    <div class="content">
      <slot />
    </div>
  </div>
</Link>
