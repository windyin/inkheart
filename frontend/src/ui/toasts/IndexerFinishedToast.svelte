<style>
  button {
    background: var(--background);
    border: 2px solid var(--foreground);
    border-radius: var(--radius-md);
    color: var(--text-color-default);
    padding: 0.4rem 0.4rem;
    cursor: pointer;
    margin-left: 1rem;
    font-size: var(--font-sm);
    line-height: 0.9rem;
  }

  button:hover {
    background: var(--card-subtle);
  }
</style>

<script lang="ts">
  const reloadPage = () => {
    window.location.reload()
  }
</script>

<div>
  Indexing finished.
  <button on:click="{reloadPage}">Refresh</button>
</div>
