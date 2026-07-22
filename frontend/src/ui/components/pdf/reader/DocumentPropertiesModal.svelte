<style>
  .body {
    width: 22rem;
    max-width: 90vw;
    background: var(--card-subtle);
    border: 1px solid var(--card-contrast);
    border-radius: var(--radius-sm);
    box-shadow: var(--elevation-2);
    overflow: hidden;
    display: flex;
    flex-direction: column;
    box-sizing: border-box;
    text-align: left;
  }

  .header {
    padding: 14px 24px;
    display: flex;
    justify-content: space-between;
    align-items: center;
    border-bottom: 1px solid var(--card-color);
  }

  h2 {
    margin: 0;
    font-size: var(--font-md);
    font-weight: var(--weight-light);
    color: var(--text-color-default);
  }

  .content {
    padding: 20px 24px 24px;
    display: grid;
    grid-template-columns: 96px 1fr;
    gap: 12px 16px;
    align-items: baseline;
  }

  .property-label {
    font-size: var(--font-sm);
    color: var(--text-color-light);
  }

  .property-value {
    font-size: var(--font-sm);
    color: var(--text-color-default);
    min-width: 0;
    word-break: break-word;
  }

  .property-value.numeric {
    font-variant-numeric: tabular-nums;
  }

  .property-value.empty {
    color: var(--text-color-light);
  }

  @media (max-width: 768px) {
    .body {
      width: 90vw;
    }
  }
</style>

<script lang="ts">
  import Modal from '../../modal/Modal.svelte'
  import IconButton from '../../button/IconButton.svelte'
  import Icon from '@iconify/svelte'

  export let open = false

  export let properties: {
    title: string
    author: string
    pages: string
    fileSize: string
    pageSize: string
  }

  const handleClose = () => {
    open = false
  }
</script>

<Modal bind:open="{open}">
  <div class="body">
    <div class="header">
      <h2>Document properties</h2>
      <IconButton onClick="{handleClose}" ariaLabel="Close">
        <Icon icon="mdi:close" width="18" />
      </IconButton>
    </div>

    <div class="content">
      <span class="property-label">Title</span>
      {#if properties.title}
        <span class="property-value">{properties.title}</span>
      {:else}
        <span class="property-value empty">-</span>
      {/if}

      <span class="property-label">Author</span>
      {#if properties.author}
        <span class="property-value">{properties.author}</span>
      {:else}
        <span class="property-value empty">-</span>
      {/if}

      <span class="property-label">Pages</span>
      {#if properties.pages}
        <span class="property-value numeric">{properties.pages}</span>
      {:else}
        <span class="property-value empty">-</span>
      {/if}

      <span class="property-label">File size</span>
      {#if properties.fileSize}
        <span class="property-value numeric">{properties.fileSize}</span>
      {:else}
        <span class="property-value empty">-</span>
      {/if}

      <span class="property-label">Page size</span>
      {#if properties.pageSize}
        <span class="property-value numeric">{properties.pageSize}</span>
      {:else}
        <span class="property-value empty">-</span>
      {/if}
    </div>
  </div>
</Modal>
