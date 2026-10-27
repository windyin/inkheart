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

  .tab-count {
    position: absolute;
    top: 1px;
    right: 1px;
    min-width: 13px;
    height: 13px;
    padding: 0 3px;
    box-sizing: border-box;
    border-radius: var(--radius-lg);
    background: var(--color-primary-400);
    color: var(--background);
    font-size: var(--font-2xs);
    line-height: 13px;
    text-align: center;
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

  .popover-row.preview .row-name {
    font-style: italic;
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
  import { tick } from 'svelte'
  import { useNavigate, useLocation } from 'svelte-navigator'
  import Icon from '@iconify/svelte'
  import Popover from '../components/popover/Popover.svelte'
  import { focusPanelItem } from '../components/popover/popover-focus'
  import { openTabs, setActive, closeTab } from '../../stores/tabs'
  import { isFirstEntry, navigateBack } from '../../lib/app-history'

  const navigate = useNavigate()
  const location = useLocation()

  $: currentPath = $location.pathname

  const goToTab = (id: string, close: () => void) => {
    setActive(id)
    navigate(`/reader/${id}`, { replace: currentPath.startsWith('/reader/') && !isFirstEntry() })
    close()
  }

  const handleCloseTab = async (index: number, fileId: string) => {
    closeTab(fileId)

    if (currentPath === `/reader/${fileId}`) {
      navigateBack()
    }

    await tick()
    focusPanelItem(index * 2)
  }
</script>

<Popover strategy="fixed" placement="right-start" width="15rem" let:close>
  <button
    slot="trigger"
    let:toggle
    let:open
    class="rail-icon"
    class:active="{open}"
    class:empty="{$openTabs.length === 0}"
    on:click="{toggle}"
    aria-label="Open documents"
    aria-haspopup="menu"
    aria-expanded="{open}"
    title="Open"
  >
    <Icon icon="mdi:book-open-outline" />
    {#if $openTabs.length > 0}
      <span class="tab-count">{$openTabs.length}</span>
    {/if}
  </button>

  <span slot="header">Open</span>

  {#if $openTabs.length > 0}
    {#each $openTabs as tab, index (tab.fileId)}
      {@const isActive = currentPath === `/reader/${tab.fileId}`}
      <div class="popover-row-wrapper">
        <button
          class="popover-row"
          class:active="{isActive}"
          class:preview="{tab.preview}"
          data-popover-item
          data-selected="{isActive ? 'true' : undefined}"
          role="menuitem"
          tabindex="-1"
          on:click="{() => goToTab(tab.fileId, close)}"
          title="{tab.title}"
        >
          <Icon icon="mdi:book-open-outline" class="icon" />
          <span class="row-name">{tab.title || 'Untitled'}</span>
        </button>

        <button
          class="row-action"
          data-popover-item
          role="menuitem"
          tabindex="-1"
          on:click="{() => handleCloseTab(index, tab.fileId)}"
          aria-label="Close {tab.title || 'Untitled'}"
          title="Close"
        >
          <Icon icon="mdi:close" />
        </button>
      </div>
    {/each}
  {:else}
    <div class="popover-empty">No open documents</div>
  {/if}
</Popover>
