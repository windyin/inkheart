<style>
  .grid {
    width: 100%;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(12rem, 1fr));
    gap: 2rem;
    padding: 2rem 3rem;
    align-items: start;
  }

  @media (--small-viewport) {
    .grid {
      padding: 1rem;
      gap: 1rem;
      grid-template-columns: repeat(auto-fill, minmax(10rem, 1fr));
    }
  }
</style>

<script lang="ts">
  import type { Collection } from '../../../../types/collections'
  import Item from '../library/Item.svelte'

  export let collection: Collection

  // Filter out items where current_item is null (deleted files)
  $: validItems = collection.items.filter((item) => item.current_item != null).map((item) => item.current_item!)
</script>

<div class="grid">
  {#each validItems as item (item.id)}
    <Item item="{item}" showCollectionButton="{true}" collectionButtonMode="toggle" />
  {/each}
</div>
