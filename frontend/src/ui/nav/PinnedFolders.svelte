<style>
  .pinned-section {
    padding: 0 0.5rem;
    margin-bottom: 1rem;
    gap: 0.1rem;

    display: flex;
    flex-direction: column;
    align-items: start;
  }

  .pinned-header {
    margin-top: 1.5rem;
    padding: 0;
  }

  .pinned-header summary {
    font-size: var(--font-xs);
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

  .pinned-header summary::after {
    content: '▸';
    display: inline-block;
    transition: transform 0.2s;
    margin-left: auto;
    cursor: pointer;
  }

  .pinned-header[open] summary::after {
    transform: rotate(90deg);
  }

  .pinned-item {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.3rem 0.3rem 0.3rem 1.2rem;
    margin: 0.125rem 0;
    border-radius: 0.25rem;
    cursor: pointer;
    transition: background-color 0.1s;
    text-decoration: none;
    color: var(--text-color);
    text-align: start;

    box-sizing: border-box;
    width: 100%;
  }

  .pinned-item.missing {
    color: var(--error-color);
    opacity: 0.7;
    cursor: default;
  }

  .pinned-item.missing .pinned-name {
    text-decoration: line-through;
  }

  .pinned-item.missing :global(.icon) {
    color: var(--error-color);
  }

  .remove-btn {
    padding: 0.25rem;
    background: none;
    border: none;
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
    border-radius: 0.25rem;
    opacity: 0;
    transition:
      opacity 0.2s,
      background-color 0.2s;
    flex-shrink: 0;
  }

  .pinned-item:hover .remove-btn {
    opacity: 0.7;
  }

  .remove-btn:hover {
    opacity: 1 !important;
    background-color: var(--danger-color);
    color: white;
  }

  .pinned-item.missing .remove-btn {
    color: var(--error-color);
  }

  .pinned-item:not(.missing) .remove-btn {
    color: var(--text-color-light);
  }

  .pinned-item:hover {
    /*background-color: var(--card-subtle);*/
  }

  .pinned-item.active {
    background-color: var(--card-contrast);
    color: white;
  }

  .pinned-name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: var(--font-sm);
  }

  .pinned-item :global(.icon) {
    flex-shrink: 0;
  }
</style>

<script lang="ts">
  import { onMount } from 'svelte'
  import { useNavigate, useLocation } from 'svelte-navigator'
  import Icon from '@iconify/svelte'
  import { pinnedFolders, missingPins, loadPins } from '../../stores/pins'
  import { removeMissingPin, removePin } from '../../services/pin-service'
  import { toast } from '@zerodevx/svelte-toast'

  const navigate = useNavigate()
  const location = useLocation()

  onMount(() => {
    loadPins()
  })

  const goToFolder = (id: string, isMissing: boolean) => {
    if (isMissing) return
    navigate(`/library/${id}`)
  }

  const handleRemove = async (id: string, isMissing: boolean, displayName: string, event: Event) => {
    event.stopPropagation()

    try {
      if (isMissing) {
        await removeMissingPin(id)
      } else {
        await removePin(id)
      }
      await loadPins()
      toast.push(isMissing ? 'Removed missing pin' : 'Folder unpinned')
    } catch (error) {
      console.error('Failed to remove pin:', error)
      toast.push('Failed to remove pin')
    }
  }

  // Combine all pins into a single list
  $: allPins = [
    ...$pinnedFolders.map((f) => ({ ...f, isMissing: false })),
    ...$missingPins.map((p) => ({ ...p, isMissing: true })),
  ]

  $: currentPath = $location.pathname
  $: isActive = (id: string) => currentPath === `/library/${id}`
</script>

{#if allPins.length > 0}
  <details class="pinned-header" open>
    <summary>Pinned</summary>
    <div class="pinned-section">
      {#each allPins as pin}
        <div
          class="pinned-item"
          class:active="{!pin.isMissing && isActive(pin.id)}"
          class:missing="{pin.isMissing}"
          on:click="{() => goToFolder(pin.id, pin.isMissing)}"
          role="button"
          tabindex="0"
          on:keydown="{(e) => e.key === 'Enter' && goToFolder(pin.id, pin.isMissing)}"
          title="{pin.last_seen_path}"
        >
          <Icon icon="mdi:folder" class="icon" />
          <span class="pinned-name">
            {pin.display_name ||
              (!pin.isMissing && 'current_item' in pin ? pin.current_item?.title : null) ||
              'Unknown'}
          </span>
          <button
            class="remove-btn"
            on:click="{(e) => handleRemove(pin.id, pin.isMissing, pin.display_name || 'Unknown', e)}"
            title="{pin.isMissing ? 'Remove this pin' : 'Unpin folder'}"
          >
            <Icon icon="mdi:close" width="1rem" />
          </button>
        </div>
      {/each}
    </div>
  </details>
{/if}
