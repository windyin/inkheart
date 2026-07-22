<style>
  .native-pdf {
    position: relative;

    display: flex;
    flex-direction: column;

    height: 100%;
    width: 100%;

    overflow: hidden;

    text-align: left;

    background: var(--reader-canvas, #525659);
  }

  .reader-body {
    position: relative;

    display: flex;

    flex: 1;
    min-height: 0;
  }

  .reader-bar-wrap {
    overflow: hidden;

    max-height: 36px;

    transition: max-height 200ms ease;
  }

  .reader-bar-wrap.collapsed {
    max-height: 0;
  }

  .sidebar-host {
    flex: 0 0 auto;
    min-height: 0;
  }

  .sidebar-host.drawer {
    position: absolute;
    top: 0;
    bottom: 0;
    left: 0;
    z-index: 20;

    box-shadow: 6px 0 20px rgba(0, 0, 0, 0.4);
  }

  .scrim {
    position: absolute;
    inset: 0;
    z-index: 15;

    background: rgba(0, 0, 0, 0.5);
  }

  .viewer-wrap {
    position: relative;

    flex: 1;
    min-height: 0;
  }

  .viewer-container {
    position: absolute;
    inset: 0;

    overflow: auto;

    scrollbar-width: thin;
    scrollbar-color: var(--card-subtle) transparent;
  }

  .viewer-container::-webkit-scrollbar {
    width: 0.5rem;
    height: 0.5rem;
  }

  .viewer-container::-webkit-scrollbar-track {
    background: transparent;
  }

  .viewer-container::-webkit-scrollbar-thumb {
    background: var(--card-subtle);
    border-radius: var(--radius-sm);
  }

  .viewer-container::-webkit-scrollbar-thumb:hover {
    background: var(--text-color-light);
  }

  .native-pdf.hand-cursor .viewer-container {
    cursor: grab;
    user-select: none;
  }

  .native-pdf.hand-cursor.panning .viewer-container {
    cursor: grabbing;
  }
</style>

<script lang="ts">
  import { onMount, onDestroy } from 'svelte'
  import { get } from 'svelte/store'
  import { navigate } from 'svelte-navigator'
  import * as pdfjsLib from 'pdfjs-dist/build/pdf.mjs'

  // needs to be set on globalThis so that pdfjs-dist can find it when it loads the worker
  ;(globalThis as unknown as { pdfjsLib: typeof pdfjsLib }).pdfjsLib = pdfjsLib

  import workerUrl from 'pdfjs-dist/build/pdf.worker.min.mjs?url'
  import './reader/pdf-viewer.curated.css'

  import ReaderBar from './reader/ReaderBar.svelte'
  import ReaderPill from './reader/ReaderPill.svelte'
  import FindPanel from './reader/FindPanel.svelte'
  import ReaderSidebar from './reader/ReaderSidebar.svelte'
  import ReaderOptionsMenu from './reader/ReaderOptionsMenu.svelte'
  import DocumentPropertiesModal from './reader/DocumentPropertiesModal.svelte'
  import EmbedModal from '../modal/EmbedModal.svelte'
  import { enrichOutline, type OutlineNode } from '../../../lib/reader/outline'
  import { buildLayers, type LayerNode } from '../../../lib/reader/layers'
  import { renderThumbnail } from '../../../lib/reader/thumbnail'
  import { formatBytes, formatPageSize } from '../../../utils/format'

  import { usingAuth } from '../../../stores/auth'
  import { getToken } from '../../../lib/localstorage'
  import { defaultZoomStore, pageSpreadModeStore } from '../../../stores/reader'
  import { selectedTheme } from '../../../stores/options'
  import { getActiveTheme, updateTheme } from '../../../lib/theme'
  import { routeUrl } from '../../../utils/path'
  import { getMeta } from '../../../utils/meta'
  import { setReaderContext, clearReaderContext } from '../../../stores/reader-context'
  import { createScrollCollapse } from '../../../lib/scroll-collapse'

  export let file = ''
  export let fileId = ''
  export let page = 1
  export let title = ''
  export let mode: 'reader' | 'fullscreen' | 'embed' = 'reader'

  type ViewerModule = typeof import('pdfjs-dist/web/pdf_viewer.mjs')

  let viewerContainer: HTMLDivElement
  let pillRef: ReaderPill

  let pdfDocument: import('pdfjs-dist').PDFDocumentProxy | null = null
  let loadingTask: import('pdfjs-dist').PDFDocumentLoadingTask | null = null
  let pdfViewer: InstanceType<ViewerModule['PDFViewer']>
  let linkService: InstanceType<ViewerModule['PDFLinkService']>
  let findController: InstanceType<ViewerModule['PDFFindController']>
  let eventBus: InstanceType<ViewerModule['EventBus']>

  let numPages = 0
  let docTitle = title
  let sidebarOpen = false
  let zoomValue = get(defaultZoomStore) as string

  let findOpen = false
  let findQuery = ''
  let findHighlightAll = true
  let matchCurrent = 0
  let matchTotal = 0

  let outlineNodes: OutlineNode[] = []
  let attachmentData: { filename: string; content: Uint8Array }[] = []
  let attachments: { filename: string; size: number }[] = []
  let layers: LayerNode[] = []
  let ocgConfig: any = null

  let SpreadMode: any = null
  let ScrollMode: any = null

  let spreadMode: 'none' | 'odd' | 'even' = get(pageSpreadModeStore)
  let scrollMode: 'page' | 'vertical' | 'horizontal' | 'wrapped' = 'vertical'
  let cursorMode: 'select' | 'hand' = 'select'
  let rotation = 0
  let presentationActive = false
  let panning = false
  let panStartX = 0
  let panStartY = 0
  let scrollStartX = 0
  let scrollStartY = 0
  let embedOpen = false
  let docPropsOpen = false
  let docProps = { title: '', author: '', pages: '', fileSize: '', pageSize: '' }

  let isMobile = false
  let mediaQuery: MediaQueryList | null = null

  const { showToolbar, register: scrollboxAction } = createScrollCollapse()

  // The bound page prop seeds the initial location.
  const initialPage = page

  $: isDark =
    $selectedTheme === 'dark' ||
    ($selectedTheme === 'system' && window.matchMedia('(prefers-color-scheme: dark)').matches)

  const authHeaders = (): Record<string, string> => (get(usingAuth) ? { Authorization: `Bearer ${getToken()}` } : {})

  const bumpPill = () => pillRef?.bump()

  const handleBack = () => navigate(-1)

  const onMediaChange = (event: MediaQueryListEvent) => {
    isMobile = event.matches
  }

  $: if (mode === 'reader') {
    setReaderContext({ title: docTitle, onBack: handleBack })
  }

  const toggleSidebar = () => {
    sidebarOpen = !sidebarOpen
  }

  const openFind = () => {
    findOpen = true
  }

  const closeFind = () => {
    findOpen = false
    eventBus?.dispatch('findbarclose', { source: null })
  }

  const dispatchFind = (type: string, findPrevious = false) => {
    eventBus?.dispatch('find', {
      source: null,
      type,
      query: findQuery,
      caseSensitive: false,
      entireWord: false,
      highlightAll: findHighlightAll,
      findPrevious,
    })
  }

  const onFindQuery = (value: string) => {
    findQuery = value
    dispatchFind('')
  }

  const findNext = () => dispatchFind('again', false)

  const findPrev = () => dispatchFind('again', true)

  const toggleHighlightAll = () => {
    findHighlightAll = !findHighlightAll
    dispatchFind('highlightallchange')
  }

  const toggleTheme = () => {
    updateTheme(getActiveTheme() === 'dark' ? 'light' : 'dark')
  }

  const openFullscreen = () => {
    window.open(`${routeUrl(`/fullscreen/${fileId}`)}?page=${page}`, '_blank')
  }

  const prevPage = () => {
    if (pdfViewer) {
      pdfViewer.currentPageNumber = Math.max(1, page - 1)
    }
  }

  const nextPage = () => {
    if (pdfViewer) {
      pdfViewer.currentPageNumber = Math.min(numPages, page + 1)
    }
  }

  const gotoPage = (n: number) => {
    if (pdfViewer) {
      pdfViewer.currentPageNumber = Math.min(Math.max(1, n), numPages)
    }
  }

  const zoomOut = () => pdfViewer?.decreaseScale()

  const zoomIn = () => pdfViewer?.increaseScale()

  const setZoom = (value: string) => {
    if (pdfViewer) {
      pdfViewer.currentScaleValue = value
    }
  }

  const renderThumb = (pageNumber: number, container: HTMLElement) => {
    if (pdfDocument) {
      renderThumbnail(pdfDocument, pageNumber, container)
    }
  }

  const onNavigateOutline = (node: OutlineNode) => {
    if (linkService && node.dest) {
      linkService.goToDestination(node.dest as Parameters<typeof linkService.goToDestination>[0])
    }
  }

  const onDownloadAttachment = (index: number) => {
    const attachment = attachmentData[index]

    if (!attachment) {
      return
    }

    const url = URL.createObjectURL(new Blob([attachment.content]))
    const link = document.createElement('a')
    link.href = url
    link.download = attachment.filename
    link.click()
    URL.revokeObjectURL(url)
  }

  const onToggleLayer = (id: string) => {
    if (!ocgConfig || !pdfViewer) {
      return
    }

    const group = ocgConfig.getGroup(id)
    ocgConfig.setVisibility(id, !group?.visible)
    pdfViewer.optionalContentConfigPromise = Promise.resolve(ocgConfig)
    layers = buildLayers(ocgConfig)
  }

  const onResetLayers = async () => {
    if (!pdfDocument || !pdfViewer) {
      return
    }

    ocgConfig = await pdfDocument.getOptionalContentConfig()
    pdfViewer.optionalContentConfigPromise = Promise.resolve(ocgConfig)
    layers = buildLayers(ocgConfig)
  }

  const setSpread = (mode: 'none' | 'odd' | 'even') => {
    spreadMode = mode
    pageSpreadModeStore.set(mode)

    if (pdfViewer && SpreadMode) {
      pdfViewer.spreadMode = SpreadMode[mode.toUpperCase()]
    }
  }

  const setScroll = (mode: 'page' | 'vertical' | 'horizontal' | 'wrapped') => {
    scrollMode = mode

    if (pdfViewer && ScrollMode) {
      pdfViewer.scrollMode = ScrollMode[mode.toUpperCase()]
    }
  }

  const setCursor = (mode: 'select' | 'hand') => {
    cursorMode = mode
  }

  const rotateCw = () => {
    rotation = (rotation + 90) % 360

    if (pdfViewer) {
      pdfViewer.pagesRotation = rotation
    }
  }

  const rotateCcw = () => {
    rotation = (rotation + 270) % 360

    if (pdfViewer) {
      pdfViewer.pagesRotation = rotation
    }
  }

  const onDownload = async () => {
    if (!pdfDocument) {
      return
    }

    const data = await pdfDocument.getData()
    const url = URL.createObjectURL(new Blob([data], { type: 'application/pdf' }))
    const link = document.createElement('a')
    link.href = url
    link.download = `${docTitle || fileId || 'document'}.pdf`
    link.click()
    URL.revokeObjectURL(url)
  }

  const openEmbed = () => {
    embedOpen = true
  }

  const openDocProps = () => {
    docPropsOpen = true
  }

  const enterPresentation = async () => {
    if (!viewerContainer || !pdfViewer) {
      return
    }

    await viewerContainer.requestFullscreen()

    presentationActive = true
    pdfViewer.scrollMode = ScrollMode.PAGE
    pdfViewer.spreadMode = SpreadMode.NONE
    pdfViewer.currentScaleValue = 'page-fit'
  }

  const exitPresentation = () => {
    presentationActive = false

    if (pdfViewer && ScrollMode) {
      pdfViewer.scrollMode = ScrollMode[scrollMode.toUpperCase()]
      pdfViewer.currentScaleValue = get(defaultZoomStore)
    }
  }

  const onFullscreenChange = () => {
    if (!document.fullscreenElement) {
      exitPresentation()
    }
  }

  const onKeydown = (event: KeyboardEvent) => {
    if (!presentationActive) {
      return
    }

    if (event.key === 'ArrowRight' || event.key === 'ArrowDown' || event.key === 'PageDown' || event.key === ' ') {
      event.preventDefault()
      gotoPage(Math.min(page + 1, numPages))
    } else if (event.key === 'ArrowLeft' || event.key === 'ArrowUp' || event.key === 'PageUp') {
      event.preventDefault()
      gotoPage(Math.max(page - 1, 1))
    }
  }

  const onWheel = (event: WheelEvent) => {
    if (!presentationActive) {
      return
    }

    event.preventDefault()

    if (event.deltaY > 0) {
      gotoPage(Math.min(page + 1, numPages))
    } else if (event.deltaY < 0) {
      gotoPage(Math.max(page - 1, 1))
    }
  }

  const onPanDown = (event: MouseEvent) => {
    if (cursorMode !== 'hand' || !viewerContainer) {
      return
    }

    panning = true
    panStartX = event.clientX
    panStartY = event.clientY
    scrollStartX = viewerContainer.scrollLeft
    scrollStartY = viewerContainer.scrollTop
    event.preventDefault()
  }

  const onPanMove = (event: MouseEvent) => {
    if (!panning || !viewerContainer) {
      return
    }

    viewerContainer.scrollLeft = scrollStartX - (event.clientX - panStartX)
    viewerContainer.scrollTop = scrollStartY - (event.clientY - panStartY)
  }

  const onPanUp = () => {
    panning = false
  }

  onMount(async () => {
    mediaQuery = window.matchMedia('(max-width: 45rem)')
    isMobile = mediaQuery.matches
    mediaQuery.addEventListener('change', onMediaChange)

    pdfjsLib.GlobalWorkerOptions.workerSrc = workerUrl

    const viewerModule: ViewerModule = await import('pdfjs-dist/web/pdf_viewer.mjs')
    const { EventBus, PDFLinkService, PDFFindController, PDFViewer } = viewerModule
    ScrollMode = viewerModule.ScrollMode
    SpreadMode = viewerModule.SpreadMode

    eventBus = new EventBus()
    linkService = new PDFLinkService({ eventBus, ignoreDestinationZoom: true })
    findController = new PDFFindController({ eventBus, linkService })

    pdfViewer = new PDFViewer({
      container: viewerContainer,
      eventBus,
      linkService,
      findController,
    })

    linkService.setViewer(pdfViewer)

    eventBus.on('pagesinit', () => {
      pdfViewer.currentScaleValue = get(defaultZoomStore)
      pdfViewer.spreadMode = SpreadMode[spreadMode.toUpperCase()]

      if (initialPage && initialPage > 0) {
        pdfViewer.currentPageNumber = initialPage
      }
    })

    eventBus.on('pagechanging', (evt: { pageNumber: number }) => {
      page = evt.pageNumber
      bumpPill()
    })

    eventBus.on('scalechanging', (evt: { scale: number; presetValue?: string }) => {
      zoomValue = evt.presetValue || String(evt.scale)
      bumpPill()
    })

    eventBus.on('updatefindmatchescount', (evt: { matchesCount: { current: number; total: number } }) => {
      matchCurrent = evt.matchesCount.current
      matchTotal = evt.matchesCount.total
    })

    eventBus.on('updatefindcontrolstate', (evt: { matchesCount?: { current: number; total: number } }) => {
      matchCurrent = evt.matchesCount?.current ?? 0
      matchTotal = evt.matchesCount?.total ?? 0
    })

    loadingTask = pdfjsLib.getDocument({
      url: file,
      httpHeaders: authHeaders(),
      wasmUrl: routeUrl('static/pdfjs-v6/wasm/'),
      cMapUrl: routeUrl('static/pdfjs/web/cmaps/'),
      cMapPacked: true,
      standardFontDataUrl: routeUrl('static/pdfjs/web/standard_fonts/'),
    })
    pdfDocument = await loadingTask.promise

    numPages = pdfDocument.numPages

    pdfViewer.setDocument(pdfDocument)
    linkService.setDocument(pdfDocument, null)

    const meta = await pdfDocument.getMetadata()
    const info = (meta?.info || {}) as { Title?: string; Author?: string }

    if (!docTitle) {
      const previewTitle = getMeta()['inkheart:preview-title']

      if (previewTitle && previewTitle !== '$OGTITLE') {
        docTitle = previewTitle
      } else if (info.Title) {
        docTitle = info.Title
      }
    }

    docProps = {
      title: info.Title || '',
      author: info.Author || '',
      pages: String(numPages),
      fileSize: '',
      pageSize: '',
    }

    try {
      const firstPage = await pdfDocument.getPage(1)
      const viewport = firstPage.getViewport({ scale: 1 })
      docProps = { ...docProps, pageSize: formatPageSize(viewport.width, viewport.height) }
    } catch (e) {
      // Page dimensions unavailable.
    }

    pdfDocument
      .getDownloadInfo()
      .then(({ length }) => {
        docProps = { ...docProps, fileSize: formatBytes(length) }
      })
      .catch(() => {})

    const rawOutline = await pdfDocument.getOutline()

    if (rawOutline) {
      outlineNodes = await enrichOutline(pdfDocument, rawOutline)
    }

    try {
      const rawAttachments = await pdfDocument.getAttachments()

      if (rawAttachments) {
        attachmentData = Object.values(rawAttachments).map((a: any) => ({ filename: a.filename, content: a.content }))
        attachments = attachmentData.map((a) => ({ filename: a.filename, size: a.content?.length ?? 0 }))
      }
    } catch (e) {
      // No attachments, or they could not be read.
    }

    try {
      ocgConfig = await pdfDocument.getOptionalContentConfig()
      layers = buildLayers(ocgConfig)
    } catch (e) {
      // No optional-content layers, or they could not be read.
    }
  })

  onDestroy(() => {
    loadingTask?.destroy()
    mediaQuery?.removeEventListener('change', onMediaChange)
    clearReaderContext()
  })
</script>

<svelte:window on:keydown="{onKeydown}" on:mousemove="{onPanMove}" on:mouseup="{onPanUp}" />
<svelte:document on:fullscreenchange="{onFullscreenChange}" />

<div class="native-pdf" class:hand-cursor="{cursorMode === 'hand'}" class:panning="{panning}">
  <div class="reader-bar-wrap" class:collapsed="{isMobile && !$showToolbar}">
    <ReaderBar
      title="{docTitle}"
      mode="{mode}"
      isMobile="{isMobile}"
      sidebarOpen="{sidebarOpen}"
      isDark="{isDark}"
      onBack="{handleBack}"
      onToggleSidebar="{toggleSidebar}"
      onOpenFind="{openFind}"
      onToggleTheme="{toggleTheme}"
      onFullscreen="{openFullscreen}"
    >
      <ReaderOptionsMenu
        slot="options"
        spreadMode="{spreadMode}"
        scrollMode="{scrollMode}"
        cursorMode="{cursorMode}"
        showFullscreen="{isMobile}"
        showTheme="{isMobile}"
        isDark="{isDark}"
        onToggleTheme="{toggleTheme}"
        onFullscreen="{openFullscreen}"
        onPresentation="{enterPresentation}"
        onDownload="{onDownload}"
        onEmbed="{openEmbed}"
        onSetSpread="{setSpread}"
        onSetScroll="{setScroll}"
        onSetCursor="{setCursor}"
        onRotateCw="{rotateCw}"
        onRotateCcw="{rotateCcw}"
        onDocumentProperties="{openDocProps}"
      />
    </ReaderBar>
  </div>

  {#if findOpen}
    <FindPanel
      isMobile="{isMobile}"
      query="{findQuery}"
      matchCurrent="{matchCurrent}"
      matchTotal="{matchTotal}"
      highlightAll="{findHighlightAll}"
      onQueryChange="{onFindQuery}"
      onNext="{findNext}"
      onPrev="{findPrev}"
      onToggleHighlight="{toggleHighlightAll}"
      onClose="{closeFind}"
    />
  {/if}

  <div class="reader-body">
    {#if sidebarOpen}
      {#if isMobile}
        <!-- svelte-ignore a11y-click-events-have-key-events a11y-no-static-element-interactions -->
        <div class="scrim" on:click="{toggleSidebar}"></div>
      {/if}

      <div class="sidebar-host" class:drawer="{isMobile}">
        <ReaderSidebar
          outlineNodes="{outlineNodes}"
          currentPage="{page}"
          numPages="{numPages}"
          attachments="{attachments}"
          layers="{layers}"
          onNavigateOutline="{onNavigateOutline}"
          onNavigatePage="{gotoPage}"
          renderThumb="{renderThumb}"
          onDownloadAttachment="{onDownloadAttachment}"
          onToggleLayer="{onToggleLayer}"
          onResetLayers="{onResetLayers}"
        />
      </div>
    {/if}

    <div class="viewer-wrap">
      <!-- svelte-ignore a11y-no-static-element-interactions -->
      <div
        class="viewer-container"
        bind:this="{viewerContainer}"
        use:scrollboxAction
        on:scroll="{bumpPill}"
        on:pointermove="{bumpPill}"
        on:mousedown="{onPanDown}"
        on:wheel|nonpassive="{onWheel}"
      >
        <div class="pdfViewer"></div>
      </div>

      <ReaderPill
        bind:this="{pillRef}"
        page="{page}"
        numPages="{numPages}"
        zoomValue="{zoomValue}"
        onPrev="{prevPage}"
        onNext="{nextPage}"
        onGotoPage="{gotoPage}"
        onZoomOut="{zoomOut}"
        onZoomIn="{zoomIn}"
        onSetZoom="{setZoom}"
      />
    </div>
  </div>

  <DocumentPropertiesModal bind:open="{docPropsOpen}" properties="{docProps}" />

  <EmbedModal
    bind:open="{embedOpen}"
    baseUrl="{`${window.location.origin}${routeUrl(`/embed/${fileId}`)}`}"
    pageNumber="{page}"
    previewText="{docTitle}"
  />
</div>
