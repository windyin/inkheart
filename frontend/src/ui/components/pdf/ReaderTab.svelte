<style>
  .reader-tab {
    height: 100%;
  }

  .reader-tab.hidden {
    display: none;
  }

  .reader-tab.hidden.legacy {
    position: absolute;
    inset: 0;
    display: block;
    visibility: hidden; /* instead of display: none; prevents zero-size layout bug. */
  }
</style>

<script lang="ts">
  import NativePdf from './NativePdf.svelte'
  import LegacyReaderTab from './LegacyReaderTab.svelte'
  import { fileUrl } from '../../../utils/api'
  import { loadPageProgress, savePageProgress, legacyReaderActiveStore } from '../../../stores/reader'
  import { updateTabTitle, takeEntryPage, entryTarget } from '../../../stores/tabs'

  export let fileId: string
  export let title = ''
  export let active = false

  let pdfRef: NativePdf
  let legacyRef: LegacyReaderTab

  let page = takeEntryPage(fileId) ?? loadPageProgress(fileId) ?? 1

  $: if (fileId && page) {
    savePageProgress(fileId, page)
  }

  $: if (active && $entryTarget?.fileId === fileId) {
    const target = takeEntryPage(fileId)

    if (target) {
      ($legacyReaderActiveStore ? legacyRef : pdfRef)?.goToPage(target)
    }
  }

  const onTitleResolved = (resolved: string) => updateTabTitle(fileId, resolved)
</script>

<div class="reader-tab" class:hidden="{!active}" class:legacy="{$legacyReaderActiveStore}">
  {#if $legacyReaderActiveStore}
    <LegacyReaderTab
      bind:this="{legacyRef}"
      fileId="{fileId}"
      title="{title}"
      bind:page="{page}"
      onTitleResolved="{onTitleResolved}"
    />
  {:else}
    <NativePdf
      bind:this="{pdfRef}"
      file="{fileUrl(fileId)}"
      fileId="{fileId}"
      title="{title}"
      bind:page="{page}"
      mode="reader"
      onTitleResolved="{onTitleResolved}"
    />
  {/if}
</div>
