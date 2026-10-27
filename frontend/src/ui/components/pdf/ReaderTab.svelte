<style>
  .reader-tab {
    height: 100%;
  }

  .reader-tab.hidden {
    display: none;
  }
</style>

<script lang="ts">
  import NativePdf from './NativePdf.svelte'
  import { fileUrl } from '../../../utils/api'
  import { loadPageProgress, savePageProgress } from '../../../stores/reader'
  import { updateTabTitle, takeEntryPage, entryTarget } from '../../../stores/tabs'

  export let fileId: string
  export let title = ''
  export let active = false

  let pdfRef: NativePdf

  let page = takeEntryPage(fileId) ?? loadPageProgress(fileId) ?? 1

  $: if (fileId && page) {
    savePageProgress(fileId, page)
  }

  $: if (active && $entryTarget?.fileId === fileId) {
    const target = takeEntryPage(fileId)

    if (target) {
      pdfRef?.goToPage(target)
    }
  }

  const onTitleResolved = (resolved: string) => updateTabTitle(fileId, resolved)
</script>

<div class="reader-tab" class:hidden="{!active}">
  <NativePdf
    bind:this="{pdfRef}"
    file="{fileUrl(fileId)}"
    fileId="{fileId}"
    title="{title}"
    bind:page="{page}"
    mode="reader"
    onTitleResolved="{onTitleResolved}"
  />
</div>
