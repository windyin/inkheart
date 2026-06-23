<style>
  .body {
    width: 25rem;
    max-width: 90vw;
    background: var(--background);
    border: 2px solid var(--card-color);
    display: flex;
    flex-direction: column;
    box-sizing: border-box;
  }

  .header {
    padding: 1.5rem 2rem;
    border-bottom: 2px solid var(--card-color);
  }

  h2 {
    margin: 0;
    font-size: var(--font-md);
    font-weight: var(--weight-body);
    color: var(--text-color-default);
  }

  .content {
    padding: 1.5rem 2rem;
    color: var(--text-color-default);
    line-height: 1.5;
  }

  .actions {
    padding: 1rem 2rem 1.5rem;
    display: flex;
    gap: 0.75rem;
    justify-content: flex-end;
  }

  button {
    padding: 0.5rem 1.25rem;
    border-radius: var(--radius-sm);
    border: none;
    font-size: var(--font-sm);
    cursor: pointer;
    transition: background 0.15s;
  }

  .cancel-btn {
    background: var(--card-color);
    color: var(--text-color-default);
  }

  .cancel-btn:hover {
    background: var(--card-subtle);
  }

  .confirm-btn {
    background: var(--danger-color);
    color: white;
  }

  .confirm-btn:hover {
    opacity: 0.9;
  }
</style>

<script lang="ts">
  import Modal from './Modal.svelte'

  export let open = false
  export let title = 'Confirm'
  export let confirmText = 'Confirm'
  export let cancelText = 'Cancel'
  export let onConfirm: () => void
  export let onCancel: (() => void) | null = null

  const handleConfirm = () => {
    onConfirm()
    open = false
  }

  const handleCancel = () => {
    if (onCancel) {
      onCancel()
    }
    open = false
  }
</script>

<Modal bind:open="{open}">
  <div class="body">
    <div class="header">
      <h2>{title}</h2>
    </div>
    <div class="content">
      <slot />
    </div>
    <div class="actions">
      <button class="cancel-btn" on:click="{handleCancel}">{cancelText}</button>
      <button class="confirm-btn" on:click="{handleConfirm}">{confirmText}</button>
    </div>
  </div>
</Modal>
