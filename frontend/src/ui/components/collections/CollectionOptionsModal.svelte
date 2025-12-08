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
    font-size: 1.1rem;
    font-weight: 400;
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
    font-size: 1.5rem;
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
    font-size: 0.9rem;
    margin-bottom: 0.5rem;
    display: block;
  }

  input[type='text'] {
    width: 100%;
    padding: 0.6rem;
    background: var(--card-color);
    border: 2px solid var(--separator-1);
    border-radius: 0.25rem;
    color: var(--text-color-default);
    font-size: 0.9rem;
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
    border-radius: 0.25rem;
    font-size: 0.9rem;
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

  export let open = false
  export let collectionName = ''
  export let collectionId = ''

  let newName = ''

  // Initialize name when modal opens
  $: if (open) {
    newName = collectionName
  }

  const handleClose = () => {
    open = false
  }

  const handleSave = () => {
    // TODO: Call API to rename collection
    console.log('Rename collection', collectionId, 'to', newName)
    handleClose()
  }

  const handleDelete = () => {
    if (window.confirm(`Are you sure you want to delete "${collectionName}"?`)) {
      // TODO: Call API to delete collection
      console.log('Delete collection', collectionId)
      handleClose()
    }
  }

  const handleKeydown = (e: KeyboardEvent) => {
    if (e.key === 'Enter') {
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
      <button class="close-button" on:click="{handleClose}" aria-label="Close">×</button>
    </div>

    <div class="content">
      <label for="collection-name">Collection Name</label>
      <input type="text" id="collection-name" bind:value="{newName}" on:keydown="{handleKeydown}" />
    </div>

    <div class="footer">
      <button class="btn-delete" on:click="{handleDelete}"> Delete </button>
      <button class="btn-save" on:click="{handleSave}" disabled="{!newName.trim()}"> Save </button>
    </div>
  </div>
</Modal>
