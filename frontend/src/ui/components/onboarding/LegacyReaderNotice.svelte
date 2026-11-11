<style>
  .body {
    width: 25.5rem;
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
    color: var(--text-color-default);
    font-size: var(--font-sm);
    line-height: 1.55;
  }

  p {
    margin: 0;
    max-width: 56ch;
  }

  p + p {
    margin-top: 12px;
  }

  .footer {
    padding: 0 24px 24px;
    display: flex;
    justify-content: flex-end;
  }

  @media (max-width: 768px) {
    .body {
      width: 95vw;
    }
  }
</style>

<script lang="ts">
  import Icon from '@iconify/svelte'
  import Modal from '../modal/Modal.svelte'
  import Button from '../button/Button.svelte'
  import IconButton from '../button/IconButton.svelte'

  export let open = false

  const close = () => {
    open = false
  }
</script>

<Modal bind:open="{open}">
  <div class="body">
    <div class="header">
      <h2>Unsupported Browser</h2>
      <IconButton onClick="{close}" ariaLabel="Close">
        <Icon icon="mdi:close" width="18" />
      </IconButton>
    </div>

    <div class="content">
      <p>This browser does not support the integrated PDF reader. The legacy reader will be used instead.</p>
      <p>To use the integrated reader, update to iOS 17.4 or later, or use a more current browser.</p>
    </div>

    <div class="footer">
      <Button variant="primary" onClick="{close}">OK</Button>
    </div>
  </div>
</Modal>
