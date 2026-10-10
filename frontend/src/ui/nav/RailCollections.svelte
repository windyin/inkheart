<style>
  .rail-icon {
    all: unset;
    cursor: pointer;
    position: relative;
    width: 32px;
    height: 32px;
    border-radius: var(--radius-sm);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--text-color-light);
    font-size: var(--font-md);
    transition:
      color 0.1s,
      background-color 0.1s;
  }

  .rail-icon:hover {
    background: var(--card-color);
    color: var(--text-color-default);
  }

  .rail-icon:focus-visible {
    box-shadow: var(--focus-ring);
  }

  .rail-icon.active {
    background: var(--foreground);
    color: var(--text-color-default);
  }

  .rail-icon.empty {
    opacity: 0.4;
  }

  .popover-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    width: 100%;
  }

  .add-btn {
    all: unset;
    box-sizing: border-box;
    width: 20px;
    height: 20px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border-radius: var(--radius-sm);
    color: var(--text-color-light);
    font-size: var(--font-sm);
    cursor: pointer;
    transition: color 0.1s;
  }

  .add-btn:hover,
  .add-btn:focus-visible {
    color: var(--text-color-default);
  }

  .add-btn:focus-visible {
    box-shadow: var(--focus-ring);
  }

  .popover-row-wrapper {
    position: relative;
  }

  .popover-row {
    all: unset;
    box-sizing: border-box;
    width: 100%;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 7px 2.2rem 7px 10px;
    border-radius: var(--radius-sm);
    color: var(--text-color-light);
    font-size: var(--font-sm);
    cursor: pointer;
    transition: background-color 0.1s;
  }

  .popover-row:hover {
    background: var(--card-color);
    color: var(--text-color-default);
  }

  .popover-row:focus-visible {
    box-shadow: var(--focus-ring);
  }

  .popover-row.active {
    background: var(--foreground);
    color: var(--text-color-default);
  }

  .popover-row :global(.icon) {
    flex-shrink: 0;
    color: var(--color-primary-400);
    font-size: var(--font-base);
  }

  .row-name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    white-space: nowrap;
    -webkit-mask-image: var(--edge-fade-mask);
    mask-image: var(--edge-fade-mask);
  }

  .row-action {
    all: unset;
    box-sizing: border-box;
    position: absolute;
    right: 0.8rem;
    top: 50%;
    transform: translateY(-50%);
    width: 20px;
    height: 20px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border-radius: var(--radius-sm);
    color: var(--text-color-light);
    opacity: 0.6;
    font-size: var(--font-sm);
    cursor: pointer;
    transition:
      color 0.1s,
      opacity 0.1s;
  }

  .row-action:hover,
  .row-action:focus-visible {
    opacity: 1;
    color: var(--text-color-default);
  }

  .row-action:focus-visible {
    box-shadow: var(--focus-ring);
  }

  .popover-empty {
    padding: 7px 10px;
    color: var(--text-color-light);
    font-size: var(--font-xs);
  }
</style>

<script lang="ts">
  import { onMount } from 'svelte'
  import { useNavigate, useLocation } from 'svelte-navigator'
  import Icon from '@iconify/svelte'
  import Popover from '../components/popover/Popover.svelte'
  import CollectionOptionsModal from '../components/collections/CollectionOptionsModal.svelte'
  import NewCollectionModal from '../components/collections/NewCollectionModal.svelte'
  import { collections, loadCollections } from '../../stores/collections'

  const navigate = useNavigate()
  const location = useLocation()

  let optionsModalOpen = false
  let newCollectionModalOpen = false
  let selectedCollectionId = ''
  let selectedCollectionName = ''

  onMount(() => {
    loadCollections()
  })

  $: currentPath = $location.pathname

  const goToCollection = (id: string, close: () => void) => {
    navigate(`/collection/${id}`)
    close()
  }

  const openCollectionOptions = (id: string, name: string, close: () => void) => {
    close()
    selectedCollectionId = id
    selectedCollectionName = name
    optionsModalOpen = true
  }

  const openNewCollection = (close: () => void) => {
    close()
    newCollectionModalOpen = true
  }
</script>

<Popover strategy="fixed" placement="right-start" width="15rem" let:close>
  <button
    slot="trigger"
    let:toggle
    let:open
    class="rail-icon"
    class:active="{open}"
    class:empty="{$collections.length === 0}"
    on:click="{toggle}"
    aria-label="Collections"
    aria-haspopup="menu"
    aria-expanded="{open}"
    title="Collections"
  >
    <Icon icon="mdi:layers-outline" />
  </button>

  <span slot="header" class="popover-header" let:close="{closeHeader}">
    <span>Collections</span>
    <button
      class="add-btn"
      data-popover-item
      role="menuitem"
      tabindex="-1"
      on:click="{() => openNewCollection(closeHeader)}"
      aria-label="New collection"
      title="New collection"
    >
      <Icon icon="mdi:plus" />
    </button>
  </span>

  {#if $collections.length > 0}
    {#each $collections as collection}
      {@const isActive = currentPath === `/collection/${collection.id}`}
      <div class="popover-row-wrapper">
        <button
          class="popover-row"
          class:active="{isActive}"
          data-popover-item
          data-selected="{isActive ? 'true' : undefined}"
          role="menuitem"
          tabindex="-1"
          on:click="{() => goToCollection(collection.id, close)}"
          title="{collection.name}"
        >
          <Icon icon="mdi:layers-outline" class="icon" />
          <span class="row-name">{collection.name}</span>
        </button>

        <button
          class="row-action"
          data-popover-item
          role="menuitem"
          tabindex="-1"
          on:click="{() => openCollectionOptions(collection.id, collection.name, close)}"
          aria-label="Options for {collection.name}"
          title="Collection options"
        >
          <Icon icon="mdi:dots-horizontal" />
        </button>
      </div>
    {/each}
  {:else}
    <div class="popover-empty">No collections</div>
  {/if}
</Popover>

<CollectionOptionsModal
  bind:open="{optionsModalOpen}"
  collectionId="{selectedCollectionId}"
  collectionName="{selectedCollectionName}"
/>
<NewCollectionModal bind:open="{newCollectionModalOpen}" />
