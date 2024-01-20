<style>
  .grid {
    /* Grid Fallback */
    display: flex;
    flex-wrap: wrap;

    /* Supports Grid */
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(15rem, 1fr));
    grid-auto-rows: minmax(20rem, auto);
    grid-gap: 2em;
  }

  .module {
    /* Demo-Specific Styles */
    display: flex;
    align-items: center;
    justify-content: center;

    /* Flex Fallback */
    margin-left: 5px;
    margin-right: 5px;
    flex: 1 1 200px;
  }

  /* If Grid is supported, remove the margin we set for the fallback */
  @supports (display: grid) {
    .module {
      margin: 0;
    }
  }
</style>

<script>
  import { link } from 'svelte-navigator'
  import CoverCard from '../card/CoverCard.svelte'
  import FolderCard from '../card/FolderCard.svelte'

  export let items = []

  $: sorted = (() => {
    let dirs = items
      .filter((d) => d.is_dir)
      .sort((a, b) => {
        if (a.title < b.title) {
          return -1
        }
        if (a.title > b.title) {
          return 1
        }
        return 0
      })

    let books = items
      .filter((d) => !d.is_dir)
      .sort((a, b) => {
        if (a.title < b.title) {
          return -1
        }
        if (a.title > b.title) {
          return 1
        }
        return 0
      })

    return [...dirs, ...books]
  })()
</script>

<div class="grid">
  {#each sorted as item}
    {#if item.is_dir}
      <a class="module" href="{`/library/${item.id}`}" use:link>
        <FolderCard title="{item.title}" />
      </a>
    {:else}
      <a class="module" href="{`/reader/${item.id}`}" use:link>
        <CoverCard src="{`/cover/${item.cover_name}`}" title="{item.title}" />
      </a>
    {/if}
  {/each}
</div>
