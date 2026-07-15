<style>
  .breadcrumb {
    display: flex;
    flex-direction: row;
    align-items: center;
    flex-wrap: nowrap;

    min-width: 0;

    font-size: var(--font-xs);
    color: var(--text-color-light);
  }

  .breadcrumb :global(a) {
    display: inline-block;

    max-width: 12rem;

    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;

    color: inherit;
    text-decoration: none;
    opacity: 0.8;
  }

  .breadcrumb :global(a:hover) {
    color: var(--text-color-default);
    text-decoration: underline;
    opacity: 1;
  }

  .separator {
    flex-shrink: 0;

    margin: 0 0.35rem;
    opacity: 0.5;
  }

  .ellipsis {
    flex-shrink: 0;
  }
</style>

<script lang="ts">
  import { Link } from 'svelte-navigator'
  import type { AncestorRecord } from '../../../../types/library-item'

  export let ancestors: AncestorRecord[] = []

  const collapseThreshold = 3
  const rootLabel = 'Files'

  $: crumbs = ancestors.map((ancestor, index) => ({
    id: ancestor.id,
    label: index === 0 ? rootLabel : ancestor.title,
    to: index === 0 ? '/' : `/library/${ancestor.id}`,
  }))

  $: collapsed = crumbs.length > collapseThreshold

  $: last = crumbs[crumbs.length - 1]
</script>

{#if crumbs.length > 0}
  <nav class="breadcrumb" aria-label="Folder path">
    {#if collapsed}
      <Link to="{crumbs[0].to}">{crumbs[0].label}</Link>
      <span class="separator">/</span>
      <span class="ellipsis">…</span>
      <span class="separator">/</span>
      <Link to="{last.to}">{last.label}</Link>
    {:else}
      {#each crumbs as crumb, index}
        {#if index > 0}
          <span class="separator">/</span>
        {/if}

        <Link to="{crumb.to}">{crumb.label}</Link>
      {/each}
    {/if}
  </nav>
{/if}
