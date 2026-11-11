<style>
  .legacy-reader {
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
    .legacy-reader {
      max-width: 100vw;
      width: 100vw;
      height: calc(100vh - var(--app-bar-height));
      height: calc(100dvh - var(--app-bar-height));
    }
  }
</style>

<script lang="ts">
  import IframePdf from './IframePdf.svelte'
  import EmbedModal from '../modal/EmbedModal.svelte'
  import Button from '../button/Button.svelte'
  import { fileUrl } from '../../../utils/api'
  import { routeUrl } from '../../../utils/path'
  import { getMeta } from '../../../utils/meta'

  export let fileId: string
  export let title = ''
  export let page = 1
  export let onTitleResolved: (title: string) => void = () => {}

  let iframePdf: IframePdf
  let embedOpen = false

  export function goToPage(pageNumber: number) {
    iframePdf?.goToPage(pageNumber)
  }

  const onDocumentTitle = (documentTitle: string) => {
    let resolved = title

    if (!resolved) {
      const previewTitle = getMeta()['inkheart:preview-title']

      if (previewTitle && previewTitle !== '$OGTITLE') {
        resolved = previewTitle
      } else if (documentTitle) {
        resolved = documentTitle
      }
    }

    if (resolved) {
      onTitleResolved(resolved)
    }
  }

  const toggleEmbed = () => {
    embedOpen = !embedOpen
  }
</script>

<div class="legacy-reader">
  <IframePdf bind:this="{iframePdf}" file="{fileUrl(fileId)}" bind:page="{page}" onDocumentTitle="{onDocumentTitle}" />
  <div class="toolbar">
    <Button variant="secondary" href="{`${routeUrl(`/fullscreen/${fileId}`)}?page=${page}`}" target="_blank">
      Fullscreen
    </Button>
    <Button variant="secondary" onClick="{toggleEmbed}">Embed</Button>
  </div>
  <EmbedModal
    bind:open="{embedOpen}"
    baseUrl="{`${window.location.origin}${routeUrl(`/embed/${fileId}`)}`}"
    pageNumber="{page}"
    previewText="{title}"
  />
</div>
