<style>
  .popover {
    position: absolute;
    top: 100%;
    left: 0;
    margin-top: 0.5rem;
    background: var(--card-color);
    border-radius: var(--radius-md);
    box-shadow: var(--elevation-2);
    min-width: 9rem;
    max-width: 18rem;
    z-index: 100;
    overflow: hidden;
  }

  .scope-item {
    padding: 0.6rem 0.9rem;
    cursor: pointer;
    color: var(--text-color-default);
    font-size: var(--font-sm);
    transition: background 0.15s;
    border-bottom: 1px solid var(--card-subtle);
    display: flex;
    align-items: center;
    gap: 0.8rem;
  }

  .scope-item:last-child {
    border-bottom: none;
  }

  .scope-item:hover {
    background: var(--card-subtle);
  }

  .scope-item.active {
    color: var(--button-primary);
    font-weight: var(--weight-body);
  }

  .icon {
    flex-shrink: 0;
    width: 1.1rem;
    height: 1.1rem;
    display: flex;
    align-items: center;
  }

  .name {
    flex: 1;
    text-align: left;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .check {
    flex-shrink: 0;
    width: 1rem;
    height: 1rem;
    color: var(--button-primary);
  }
</style>

<script lang="ts">
  import Icon from '@iconify/svelte'
  import { searchScope, setFolderScope, setGlobalScope } from '../../../../../stores/search-scope'

  export let currentFolderId: string | null = null
  export let currentFolderName: string = ''
  export let onClose: () => void

  const selectFolder = () => {
    if (currentFolderId && currentFolderName) {
      setFolderScope(currentFolderId, currentFolderName)
      onClose()
    }
  }

  const selectGlobal = () => {
    setGlobalScope()
    onClose()
  }

  $: isFolderActive = $searchScope.type === 'folder'
  $: isGlobalActive = $searchScope.type === 'global'
</script>

<div class="popover">
  {#if currentFolderId && currentFolderName}
    <div
      class="scope-item"
      class:active="{isFolderActive}"
      on:mousedown="{(e) => e.preventDefault()}"
      on:click="{selectFolder}"
      on:keydown="{(e) => e.key === 'Enter' && selectFolder()}"
      role="button"
      tabindex="0"
    >
      <span class="icon">
        <Icon icon="carbon:folder" width="1.1rem" />
      </span>
      <span class="name">{currentFolderName}</span>
      {#if isFolderActive}
        <span class="check"><Icon icon="mdi:check" width="1rem" /></span>
      {/if}
    </div>
  {/if}

  <div
    class="scope-item"
    class:active="{isGlobalActive}"
    on:mousedown="{(e) => e.preventDefault()}"
    on:click="{selectGlobal}"
    on:keydown="{(e) => e.key === 'Enter' && selectGlobal()}"
    role="button"
    tabindex="0"
  >
    <span class="icon">
      <Icon icon="mdi:collection" width="1.1rem" />
    </span>
    <span class="name">All files</span>
    {#if isGlobalActive}
      <span class="check"><Icon icon="mdi:check" width="1rem" /></span>
    {/if}
  </div>
</div>
