<style>
  .open-section {
    margin-bottom: 1rem;

    display: flex;
    flex-direction: column;
  }

  .open-header {
    margin-top: 18px;
    padding: 0;
  }

  .open-header summary {
    font-size: var(--font-2xs);
    font-weight: var(--weight-label);
    text-transform: uppercase;
    color: var(--text-color-light);
    padding: 0 10px;
    margin: 0 0 6px;
    letter-spacing: var(--tracking-label);
    display: flex;
    justify-content: space-between;
    align-items: center;

    cursor: pointer;
  }

  .open-header summary .chevron {
    display: inline-flex;
    align-items: center;
    color: var(--text-color-light);
    font-size: var(--font-sm);
    transition: transform 0.2s;
  }

  .open-header:not([open]) summary .chevron {
    transform: rotate(-90deg);
  }

  .open-item {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 7px 10px;
    border-radius: var(--radius-sm);
    cursor: pointer;
    transition: background-color 0.1s;
    text-decoration: none;
    text-align: left;
    color: var(--text-color-light);
    font-size: var(--font-sm);

    box-sizing: border-box;
    width: 100%;
    user-select: none;
  }

  .open-item.preview .open-name {
    font-style: italic;
  }

  .close-btn {
    padding: 0;
    background: none;
    border: none;
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
    opacity: 0;
    transition:
      opacity 0.2s,
      color 0.2s;
    flex-shrink: 0;
    color: var(--text-color-light);
  }

  .open-item:hover .close-btn {
    opacity: 0.7;
  }

  .close-btn:hover {
    opacity: 1 !important;
    color: var(--text-color-default);
  }

  .open-item:hover {
    background-color: var(--card-color);
    color: var(--text-color-default);
  }

  .open-item.active {
    background-color: var(--foreground);
    color: var(--text-color-default);
  }

  .open-name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    white-space: nowrap;
  }

  .open-item :global(.icon) {
    flex-shrink: 0;
    color: var(--color-primary-400);
    font-size: var(--font-base);
  }
</style>

<script lang="ts">
  import { useNavigate, useLocation } from 'svelte-navigator'
  import Icon from '@iconify/svelte'
  import { openTabs, setActive, closeTab, keepTab } from '../../stores/tabs'
  import { hoverScroll } from '../../lib/hover-scroll'
  import { isFirstEntry, navigateBack } from '../../lib/app-history'

  const navigate = useNavigate()
  const location = useLocation()

  $: currentPath = $location.pathname
  $: isActive = (id: string) => currentPath === `/reader/${id}`

  const goToTab = (id: string) => {
    setActive(id)
    navigate(`/reader/${id}`, { replace: currentPath.startsWith('/reader/') && !isFirstEntry() })
  }

  const handleClose = (id: string, event: Event) => {
    event.stopPropagation()
    closeTab(id)

    if (isActive(id)) {
      navigateBack()
    }
  }
</script>

{#if $openTabs.length > 0}
  <details class="open-header" open>
    <summary
      ><span>Open · {$openTabs.length}</span><span class="chevron"><Icon icon="mdi:chevron-down" /></span></summary
    >
    <div class="open-section">
      {#each $openTabs as tab (tab.fileId)}
        <div
          class="open-item"
          class:active="{isActive(tab.fileId)}"
          class:preview="{tab.preview}"
          on:click="{() => goToTab(tab.fileId)}"
          on:dblclick="{() => keepTab(tab.fileId)}"
          role="button"
          tabindex="0"
          on:keydown="{(e) => e.key === 'Enter' && goToTab(tab.fileId)}"
          title="{tab.preview ? `${tab.title}\nDouble-click to keep.` : tab.title}"
        >
          <Icon icon="mdi:book-open-outline" class="icon" />
          <span class="open-name" use:hoverScroll>{tab.title || 'Untitled'}</span>
          <button
            class="close-btn"
            on:click="{(e) => handleClose(tab.fileId, e)}"
            aria-label="Close {tab.title || 'Untitled'}"
            title="Close"
          >
            <Icon icon="mdi:close" width="1rem" />
          </button>
        </div>
      {/each}
    </div>
  </details>
{/if}
