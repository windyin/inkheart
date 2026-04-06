<style>
  .wrapper {
    width: 100%;
  }

  .inner-wrapper {
    display: grid;
    align-items: center;
    grid-template-columns: repeat(auto-fill, minmax(12rem, 1fr));

    grid-gap: 2rem 0rem;
  }

  .with-content {
    padding: 2rem 4rem;
  }

  .result-item {
    position: relative;
  }

  .page-badge {
    position: absolute;
    bottom: 0.5rem;
    right: 0.5rem;
    background: var(--button-primary, #4a6fa5);
    color: white;
    font-size: 0.7rem;
    padding: 0.15rem 0.4rem;
    border-radius: 0.25rem;
    pointer-events: none;
  }

  @media (--small-viewport) {
    .inner-wrapper {
      grid-template-columns: repeat(auto-fill, minmax(8rem, 1fr));

      grid-gap: 2rem 0rem;
    }

    .with-content {
      padding: 2rem 1rem;
    }
  }
</style>

<script lang="ts">
  import type { SearchResultItem } from '../../../../../types/library-item'
  import Item from '../Item.svelte'
  import { activeCollectionId } from '../../../../../stores/collections'

  export let results: SearchResultItem[] = []

  // Use toggle mode when in collection, popover mode otherwise
  let buttonMode: 'toggle' | 'popover'
  $: buttonMode = $activeCollectionId ? 'toggle' : 'popover'
</script>

<div class="wrapper">
  <div class="inner-wrapper {results.length > 0 ? 'with-content' : ''}">
    {#each results as item}
      <div class="result-item">
        <Item
          item="{item}"
          small="{true}"
          showCollectionButton="{true}"
          collectionButtonMode="{buttonMode}"
          pageNum="{item.page_num}"
        />

        {#if item.search_source === 'content' && item.page_num !== undefined}
          <span class="page-badge">p. {item.page_num + 1}</span>
        {/if}
      </div>
    {/each}
  </div>
</div>
