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
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    flex: 1;
    padding-right: 1rem;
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
    justify-content: space-between;
    align-items: center;
    border-top: 2px solid var(--card-color);
    padding-top: 1rem;
  }

  button {
    padding: 0.6rem 1.5rem;
    border: none;
    border-radius: var(--radius-sm);
    font-size: var(--font-sm);
    cursor: pointer;
    transition: all 0.15s;
  }

  .btn-delete {
    background: transparent;
    color: var(--danger-color);
    border: 2px solid var(--danger-color);
  }

  .btn-delete:hover {
    background: var(--danger-color);
    color: white;
  }

  .btn-save {
    background: var(--button-primary);
    color: white;
  }

  .btn-save:hover {
    opacity: 0.9;
  }

  .btn-save:disabled {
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
  import ConfirmDialog from '../modal/ConfirmDialog.svelte'
  import { renameCollection, deleteCollection } from '../../../services/collection-service'
  import { loadCollections } from '../../../stores/collections'
  import { toast } from '@zerodevx/svelte-toast'
  import { useNavigate } from 'svelte-navigator'

  export let open = false
  export let collectionName = ''
  export let collectionId = ''

  const navigate = useNavigate()

  let newName = ''
  let saving = false
  let showDeleteConfirm = false

  // Initialize name when modal opens
  $: if (open) {
    newName = collectionName
  }

  const handleClose = () => {
    if (!saving) {
      open = false
    }
  }

  const handleSave = async () => {
    if (!newName.trim() || newName === collectionName || saving) return

    try {
      saving = true
      await renameCollection(collectionId, newName.trim())
      await loadCollections()
      toast.push('Collection renamed')
      open = false
    } catch (error) {
      console.error('Failed to rename collection:', error)
      toast.push('Failed to rename collection')
    } finally {
      saving = false
    }
  }

  const handleDeleteClick = () => {
    showDeleteConfirm = true
  }

  const handleConfirmDelete = async () => {
    saving = true
    try {
      await deleteCollection(collectionId)
      toast.push('Collection deleted')
      await loadCollections()
      open = false
      navigate('/') // Navigate to library root after deletion
    } catch (error) {
      console.error('Failed to delete collection:', error)
      toast.push('Failed to delete collection')
    } finally {
      saving = false
    }
  }

  const handleKeydown = (e: KeyboardEvent) => {
    if (e.key === 'Enter' && !saving) {
      e.preventDefault()
      if (newName.trim()) {
        handleSave()
      }
    }
  }
</script>

<Modal bind:open="{open}">
  <div class="body">
    <div class="header">
      <h2 title="{collectionName}">Edit Collection</h2>
      <button class="close-button" on:click="{handleClose}" aria-label="Close" disabled="{saving}">×</button>
    </div>

    <div class="content">
      <label for="collection-name">Collection Name</label>
      <input type="text" id="collection-name" bind:value="{newName}" on:keydown="{handleKeydown}" disabled="{saving}" />
    </div>

    <div class="footer">
      <button class="btn-delete" on:click="{handleDeleteClick}" disabled="{saving}">
        {saving ? 'Deleting...' : 'Delete'}
      </button>
      <button
        class="btn-save"
        on:click="{handleSave}"
        disabled="{!newName.trim() || newName === collectionName || saving}"
      >
        {saving ? 'Saving...' : 'Save'}
      </button>
    </div>
  </div>
</Modal>

<ConfirmDialog
  bind:open="{showDeleteConfirm}"
  title="Delete Collection"
  confirmText="Delete"
  cancelText="Cancel"
  onConfirm="{handleConfirmDelete}"
>
  <p>Are you sure you want to delete <strong>"{collectionName}"</strong>?</p>
  <p>This action cannot be undone.</p>
</ConfirmDialog>
