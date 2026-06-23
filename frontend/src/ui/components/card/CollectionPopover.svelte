<style>
  .popover {
    position: absolute;
    top: 2rem;
    right: 0;
    background: var(--card-color);
    border-radius: var(--radius-sm);
    box-shadow: var(--elevation-2);
    min-width: 12rem;
    max-width: 16rem;
    z-index: 100;
    overflow: hidden;
  }

  .collection-item {
    padding: 0.75rem 1rem;
    cursor: pointer;
    color: var(--text-color-default);
    font-size: var(--font-sm);
    transition: background 0.15s;
    border-bottom: 1px solid var(--card-subtle);
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  .collection-item:last-child {
    border-bottom: none;
  }

  .collection-item:hover {
    background: var(--card-subtle);
  }

  .collection-item.create {
    color: var(--button-primary);
    font-weight: var(--weight-body);
  }

  .collection-item.in-collection {
    opacity: 0.5;
  }

  .icon {
    flex-shrink: 0;
    width: 1rem;
    height: 1rem;
  }

  .name {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>

<script lang="ts">
  import Icon from '@iconify/svelte'
  import { toast } from '@zerodevx/svelte-toast'
  import { collections, loadCollections } from '../../../stores/collections'
  import { addItemToCollection } from '../../../services/collection-service'

  export let itemId: string
  export let onClose: () => void
  export let onCreateNew: () => void

  const handleAddToCollection = async (collectionId: string) => {
    try {
      await addItemToCollection(collectionId, itemId)
      const collection = $collections.find((c) => c.id === collectionId)
      toast.push(`Added to ${collection?.name || 'collection'}`)
      await loadCollections()
      onClose()
    } catch (error) {
      console.error('Failed to add to collection:', error)
      toast.push('Failed to add to collection')
    }
  }

  // Check if item is already in each collection
  const isInCollection = (collectionId: string) => {
    const collection = $collections.find((c) => c.id === collectionId)
    return collection?.items.some((item) => item.id === itemId) || false
  }
</script>

<div class="popover">
  {#if $collections.length > 0}
    {#each $collections as collection (collection.id)}
      <div
        class="collection-item"
        class:in-collection="{isInCollection(collection.id)}"
        on:click="{() => handleAddToCollection(collection.id)}"
        on:keydown="{(e) => e.key === 'Enter' && handleAddToCollection(collection.id)}"
        role="button"
        tabindex="0"
      >
        <span class="icon">
          <Icon icon="{isInCollection(collection.id) ? 'mdi:check' : 'mdi:plus'}" width="1rem" />
        </span>
        <span class="name">{collection.name}</span>
      </div>
    {/each}
  {/if}
  <div
    class="collection-item create"
    on:click="{() => {
      onClose()
      onCreateNew()
    }}"
    on:keydown="{(e) => {
      if (e.key === 'Enter') {
        onClose()
        onCreateNew()
      }
    }}"
    role="button"
    tabindex="0"
  >
    <span class="icon">
      <Icon icon="mdi:plus-circle" width="1rem" />
    </span>
    <span class="name">Create new collection</span>
  </div>
</div>
