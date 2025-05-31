<style>
  button {
    background: var(--background);
    border: 2px solid var(--foreground);
    border-radius: 0.5rem;
    color: var(--text-color-default);
    padding: 0.4rem 0.4rem;
    cursor: pointer;
    margin-left: 1rem;
    font-size: 0.9rem;
    line-height: 0.9rem;
  }

  button:hover {
    background: #eee;
  }
</style>

<script lang="ts">
  export let toastId: number

  const reloadPage = () => {
    window.location.reload()
  }
</script>

<div>
  Indexing finished.
  <button on:click="{reloadPage}">Refresh</button>
</div>
