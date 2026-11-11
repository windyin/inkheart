<style>
  main {
    /* max-width: calc(100vw - 5rem); */
    height: 100%;

    box-sizing: border-box;
    overflow-y: hidden;
  }

  .toolbar {
    position: fixed;
    right: 2rem;
    bottom: 1.5rem;

    display: flex;
    flex-direction: row;
    align-items: center;
    gap: 0.75rem;
  }

  @media (--small-viewport) {
    main {
      max-width: 100vw;
      width: 100vw;
      height: calc(100vh - var(--app-bar-height));
      height: calc(100dvh - var(--app-bar-height));
    }
  }
</style>

<script lang="ts">
  import IframePdf from '../ui/components/pdf/IframePdf.svelte'
  import EmbedModal from '../ui/components/modal/EmbedModal.svelte'
  import LegacyReaderNotice from '../ui/components/onboarding/LegacyReaderNotice.svelte'
  import Button from '../ui/components/button/Button.svelte'
  import { useLocation } from 'svelte-navigator'
  import { get } from 'svelte/store'
  import queryString from 'query-string'
  import { fileUrl } from '../utils/api'
  import { routeUrl } from '../utils/path'
  import {
    loadPageProgress,
    savePageProgress,
    legacyReaderActiveStore,
    nativeReaderSupported,
    legacyReaderNoticeShownStore,
    openInNewTabStore,
  } from '../stores/reader'
  import { openOrActivate, openPreview, setEntryPage } from '../stores/tabs'

  export let file = ''

  let modalOpen = false
  let noticeOpen = !nativeReaderSupported && !get(legacyReaderNoticeShownStore)

  if (noticeOpen) {
    legacyReaderNoticeShownStore.set(true)
  }

  let location = useLocation()

  const getHashValue = (key: string) => {
    const matches = $location.hash.match(new RegExp(`${key}=([^&]*)`))
    return matches ? matches[1] : null
  }

  let page: string = (queryString.parse($location.search)['page'] as string) || getHashValue('page') || ''

  // Load saved progress if no explicit page in URL
  const savedPage = page ? null : loadPageProgress(file)
  let currentPage = parseInt(page) || savedPage || 1
  let previewTitle

  // Save reading progress when page changes
  $: if ($legacyReaderActiveStore && currentPage && file) {
    savePageProgress(file, currentPage)
  }

  $: navPreviewTitle = $location.state?.previewTitle || ''

  const entryFileId = file
  const entryPage = parseInt(page) || null

  if (!get(legacyReaderActiveStore)) {
    const entryTitle = $location.state?.previewTitle || ''

    if (entryPage) {
      setEntryPage(entryFileId, entryPage)
    }

    if ($location.state?.forceNewTab || get(openInNewTabStore)) {
      openOrActivate(entryFileId, entryTitle)
    } else {
      openPreview(entryFileId, entryTitle)
    }
  }

  const handleEmbedClick = () => {
    modalOpen = !modalOpen
  }
</script>

{#if $legacyReaderActiveStore}
  <main>
    <IframePdf file="{fileUrl(file)}" bind:page="{currentPage}" bind:previewTitle="{previewTitle}" />
    <div class="toolbar">
      <Button variant="secondary" href="{`${routeUrl(`/fullscreen/${file}`)}?page=${currentPage}`}" target="_blank">
        Fullscreen
      </Button>
      <Button variant="secondary" onClick="{handleEmbedClick}">Embed</Button>
    </div>
    <EmbedModal
      bind:open="{modalOpen}"
      baseUrl="{`${window.location.origin}${routeUrl(`/embed/${file}`)}`}"
      pageNumber="{currentPage}"
      previewText="{navPreviewTitle || previewTitle}"
    />
    <LegacyReaderNotice bind:open="{noticeOpen}" />
  </main>
{/if}
