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

  .popover-row.missing {
    color: var(--error-color);
    opacity: 0.7;
    cursor: default;
  }

  .popover-row.missing .row-name {
    text-decoration: line-through;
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
  }

  .row-action:focus-visible {
    box-shadow: var(--focus-ring);
  }

  .row-action.missing {
    color: var(--error-color);
  }

  .row-action:not(.missing):hover,
  .row-action:not(.missing):focus-visible {
    color: var(--danger-color);
  }

  .popover-empty {
    padding: 7px 10px;
    color: var(--text-color-light);
    font-size: var(--font-xs);
  }
</style>

<script lang="ts">
  import { onMount, tick } from 'svelte'
  import { useNavigate, useLocation } from 'svelte-navigator'
  import Icon from '@iconify/svelte'
  import { toast } from '@zerodevx/svelte-toast'
  import Popover from '../components/popover/Popover.svelte'
  import { focusPanelItem } from '../components/popover/popover-focus'
  import { pinnedFolders, missingPins, loadPins } from '../../stores/pins'
  import { addPin, removePin, removeMissingPin } from '../../services/pin-service'
  import { pushUndoToast } from '../../lib/undo-toast'

  const navigate = useNavigate()
  const location = useLocation()

  onMount(() => {
    loadPins()
  })

  $: allPins = [
    ...$pinnedFolders.map((f) => ({ ...f, isMissing: false })),
    ...$missingPins.map((p) => ({ ...p, isMissing: true })),
  ]

  $: currentPath = $location.pathname

  const goToFolder = (id: string, isMissing: boolean, close: () => void) => {
    if (isMissing) {
      return
    }

    navigate(`/library/${id}`)
    close()
  }

  const restorePin = async (id: string, displayName?: string) => {
    try {
      await addPin(id, displayName)
      await loadPins()
    } catch (error) {
      console.error('Failed to restore pin:', error)
      toast.push('Failed to restore pin')
    }
  }

  const handleUnpin = async (index: number, id: string, isMissing: boolean, displayName?: string) => {
    try {
      if (isMissing) {
        await removeMissingPin(id)
        await loadPins()
        toast.push('Removed missing pin')
      } else {
        await removePin(id)
        await loadPins()
        pushUndoToast('Folder unpinned', () => restorePin(id, displayName))
      }

      await tick()

      // Each row renders a row button and an action button, so row N starts at item index N * 2.
      focusPanelItem(index * 2)
    } catch (error) {
      console.error('Failed to remove pin:', error)
      toast.push('Failed to remove pin')
    }
  }
</script>

<Popover strategy="fixed" placement="right-start" width="15rem" let:close>
  <button
    slot="trigger"
    let:toggle
    let:open
    class="rail-icon"
    class:active="{open}"
    class:empty="{allPins.length === 0}"
    on:click="{toggle}"
    aria-label="Pinned"
    aria-haspopup="menu"
    aria-expanded="{open}"
    title="Pinned"
  >
    <Icon icon="mdi:pin-outline" />
  </button>

  <span slot="header">Pinned</span>

  {#if allPins.length > 0}
    {#each allPins as pin, index}
      {@const isActive = !pin.isMissing && currentPath === `/library/${pin.id}`}
      {@const name =
        pin.display_name || (!pin.isMissing && 'current_item' in pin ? pin.current_item?.title : null) || 'Unknown'}
      <div class="popover-row-wrapper">
        <button
          class="popover-row"
          class:active="{isActive}"
          class:missing="{pin.isMissing}"
          data-popover-item
          data-selected="{isActive ? 'true' : undefined}"
          role="menuitem"
          tabindex="-1"
          on:click="{() => goToFolder(pin.id, pin.isMissing, close)}"
          title="{pin.last_seen_path}"
        >
          <Icon icon="mdi:pin-outline" class="icon" />
          <span class="row-name">{name}</span>
        </button>

        <button
          class="row-action"
          class:missing="{pin.isMissing}"
          data-popover-item
          role="menuitem"
          tabindex="-1"
          on:click="{() => handleUnpin(index, pin.id, pin.isMissing, pin.display_name || undefined)}"
          aria-label="Unpin {name}"
          title="{pin.isMissing ? 'Remove this pin' : 'Unpin folder'}"
        >
          <Icon icon="mdi:close" />
        </button>
      </div>
    {/each}
  {:else}
    <div class="popover-empty">No pinned folders</div>
  {/if}
</Popover>
