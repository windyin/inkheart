<style>
  .collections-section {
    padding: 0 0.5rem;
    margin-bottom: 1rem;
    gap: 0.1rem;

    display: flex;
    flex-direction: column;
    align-items: start;
  }

  .collections-header {
    margin-top: 1.5rem;
    padding: 0;
  }

  .collections-header summary {
    font-size: 0.75rem;
    font-weight: 600;
    text-transform: uppercase;
    color: var(--text-color-light);
    opacity: 0.7;
    padding: 0 0.7rem;
    margin: 0 0.5rem 0.25rem 0.5rem;
    letter-spacing: 0.05em;
    text-align: start;
    display: flex;
    justify-content: space-between;
    align-items: center;

    cursor: pointer;
  }

  .collections-header summary::after {
    content: '▸';
    display: inline-block;
    transition: transform 0.2s;
    margin-left: auto;
    cursor: pointer;
  }

  .collections-header[open] summary::after {
    transform: rotate(90deg);
  }

  .collection-item {
    position: relative;
    display: block;
    padding: 0.2rem 0.2rem 0.2rem 1rem;
    border-radius: 0.25rem;
    cursor: pointer;
    transition: background-color 0.1s;
    text-decoration: none;
    color: var(--text-color);
    text-align: start;

    box-sizing: border-box;
    width: 100%;
  }

  .collection-item:hover {
    background-color: var(--card-subtle);
  }

  .collection-item.active {
    background-color: var(--card-contrast);
    color: white;
  }

  .collection-name {
    display: block;
    font-size: 0.9rem;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .menu-btn {
    position: absolute;
    top: 50%;
    right: 0.25rem;
    transform: translateY(-50%);
    padding: 0.2rem;
    background: rgba(0, 0, 0, 0.3);
    border: none;
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
    border-radius: 0.25rem;
    opacity: 0;
    transition: opacity 0.2s;
    color: var(--text-color-light);
  }

  .collection-item:hover .menu-btn {
    opacity: 1;
  }

  .menu-btn:hover {
    color: white;
  }

  .collection-item.active .menu-btn {
    background: rgba(255, 255, 255, 0.2);
    color: white;
  }

  .collection-item.active .menu-btn:hover {
    color: rgba(255, 255, 255, 1);
  }
</style>

<script lang="ts">
  import { onMount } from 'svelte'
  import { useNavigate, useLocation } from 'svelte-navigator'
  import Icon from '@iconify/svelte'
  import CollectionOptionsModal from '../components/collections/CollectionOptionsModal.svelte'

  const navigate = useNavigate()
  const location = useLocation()

  // TODO: Replace with actual collections store
  let collections: Array<{ id: string; name: string }> = []

  // Modal state
  let modalOpen = false
  let selectedCollectionId = ''
  let selectedCollectionName = ''

  onMount(() => {
    // TODO: Load collections from store
    // For now, using mock data for testing
    collections = [
      { id: '1', name: 'Research Papers' },
      { id: '2', name: 'Technical Documentation' },
      { id: '3', name: 'Very Long Collection Name That Should Truncate With Ellipsis' },
    ]
  })

  const goToCollection = (id: string) => {
    // TODO: Implement navigation to collection view
    console.log('Navigate to collection:', id)
    // navigate(`/collection/${id}`)
  }

  const handleMenuClick = (id: string, name: string, event: Event) => {
    event.stopPropagation()
    selectedCollectionId = id
    selectedCollectionName = name
    modalOpen = true
  }

  $: currentPath = $location.pathname
  $: isActive = (id: string) => currentPath === `/collection/${id}`
</script>

{#if collections.length > 0}
  <details class="collections-header" open>
    <summary>Collections</summary>
    <div class="collections-section">
      {#each collections as collection}
        <div
          class="collection-item"
          class:active="{isActive(collection.id)}"
          on:click="{() => goToCollection(collection.id)}"
          role="button"
          tabindex="0"
          on:keydown="{(e) => e.key === 'Enter' && goToCollection(collection.id)}"
          title="{collection.name}"
        >
          <span class="collection-name">
            {collection.name}
          </span>
          <button
            class="menu-btn"
            on:click="{(e) => handleMenuClick(collection.id, collection.name, e)}"
            title="Collection options"
          >
            <Icon icon="mdi:dots-horizontal" width="1.2rem" />
          </button>
        </div>
      {/each}
    </div>
  </details>
{/if}

<CollectionOptionsModal
  bind:open="{modalOpen}"
  collectionId="{selectedCollectionId}"
  collectionName="{selectedCollectionName}"
/>
