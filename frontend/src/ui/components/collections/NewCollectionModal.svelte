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
    display: flex;
    justify-content: space-between;
    align-items: center;
  }

  h2 {
    margin: 0;
    font-size: var(--font-md);
    font-weight: var(--weight-body);
    color: var(--text-color-default);
  }

  .close-button {
    all: unset;
    cursor: pointer;
    color: var(--text-color-light);
    font-size: var(--font-2xl);
    flex-shrink: 0;
  }

  .close-button:hover {
    color: var(--text-color-default);
  }

  .content {
    padding: 1.5rem 2rem;
  }

  label {
    color: var(--text-color-default);
    font-size: var(--font-sm);
    margin-bottom: 0.5rem;
    display: block;
  }

  input[type='text'] {
    width: 100%;
    padding: 0.6rem;
    background: var(--card-color);
    border: 2px solid var(--separator-1);
    border-radius: var(--radius-sm);
    color: var(--text-color-default);
    font-size: var(--font-sm);
    box-sizing: border-box;
  }

  input[type='text']:focus {
    outline: none;
    border-color: var(--button-primary);
  }

  .footer {
    padding: 0 2rem 1.5rem 2rem;
    display: flex;
    justify-content: flex-end;
    gap: 0.75rem;
  }

  button {
    padding: 0.6rem 1.5rem;
    border: none;
    border-radius: var(--radius-sm);
    font-size: var(--font-sm);
    cursor: pointer;
    transition: all 0.15s;
  }

  .btn-cancel {
    background: var(--card-color);
    color: var(--text-color-default);
  }

  .btn-cancel:hover {
    background: var(--card-subtle);
  }

  .btn-create {
    background: var(--button-primary);
    color: white;
  }

  .btn-create:hover {
    opacity: 0.9;
  }

  .btn-create:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  @media (max-width: 768px) {
    .body {
      width: 95vw;
    }

    .header,
    .content,
    .footer {
      padding: 1rem 1.5rem;
    }
  }
</style>

<script lang="ts">
  import Modal from '../modal/Modal.svelte'
  import { createCollection } from '../../../services/collection-service'
  import { loadCollections } from '../../../stores/collections'
  import { toast } from '@zerodevx/svelte-toast'

  export let open = false

  let name = ''
  let creating = false

  // Reset name when modal opens
  $: if (open) {
    name = ''
  }

  const handleClose = () => {
    if (!creating) {
      open = false
    }
  }

  const handleCreate = async () => {
    if (!name.trim() || creating) return

    try {
      creating = true
      await createCollection(name.trim())
      await loadCollections()
      toast.push('Collection created')
      open = false
    } catch (error) {
      console.error('Failed to create collection:', error)
      toast.push('Failed to create collection')
    } finally {
      creating = false
    }
  }

  const handleKeydown = (e: KeyboardEvent) => {
    if (e.key === 'Enter' && !creating) {
      e.preventDefault()
      if (name.trim()) {
        handleCreate()
      }
    }
  }
</script>

<Modal bind:open="{open}">
  <div class="body">
    <div class="header">
      <h2>New Collection</h2>
      <button class="close-button" on:click="{handleClose}" aria-label="Close" disabled="{creating}">×</button>
    </div>

    <div class="content">
      <label for="collection-name">Collection Name</label>
      <input
        type="text"
        id="collection-name"
        bind:value="{name}"
        on:keydown="{handleKeydown}"
        disabled="{creating}"
        placeholder="Enter collection name..."
      />
    </div>

    <div class="footer">
      <button class="btn-cancel" on:click="{handleClose}" disabled="{creating}">Cancel</button>
      <button class="btn-create" on:click="{handleCreate}" disabled="{!name.trim() || creating}">
        {creating ? 'Creating...' : 'Create'}
      </button>
    </div>
  </div>
</Modal>
