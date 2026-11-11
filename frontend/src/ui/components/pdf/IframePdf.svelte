<style>
  .container {
    height: 100%;
    width: 100%;
  }

  .viewer {
    width: 100%;
    height: 100%;
    border: none;
  }

  @media (--small-viewport) {
    .container {
      width: calc(100% - 0.25rem);
      height: 100%;
    }
  }
</style>

<script lang="ts">
  import { onDestroy } from 'svelte'
  import { get } from 'svelte/store'
  import { navigateBack } from '../../../lib/app-history'
  import { defaultZoomStore } from '../../../stores/reader'
  import { activeTheme, updateTheme } from '../../../lib/theme'

  import IframeToolbarBackButton from './IframeToolbarBackButton.svelte'
  import IframeToolbarDarkModeButton from './IframeToolbarDarkModeButton.svelte'

  export let page = 1
  export let file: string
  export let showBackButton = true
  export let onDocumentTitle: (title: string) => void = () => {}

  const page_internal = page

  let iframe: HTMLIFrameElement

  let pdfApp: any

  let injectedControls: { $destroy: () => void }[] = []

  export function goToPage(pageNumber: number) {
    if (pdfApp?.pdfDocument && pageNumber >= 1 && pageNumber <= pdfApp.pagesCount) {
      pdfApp.page = pageNumber
    }
  }

  const pdfload = () => {
    if (iframe.contentWindow) {
      pdfApp = (iframe.contentWindow as any).PDFViewerApplication
      pdfApp.initializedPromise.then(() => {
        pdfApp.eventBus.on('pagesinit', (e) => {
          // Set initial zoom level from store
          const zoom = get(defaultZoomStore)
          if (zoom) {
            pdfApp.pdfViewer.currentScaleValue = zoom
          }
        })

        pdfApp.eventBus.on('pagechanging', (e) => {
          page = e.pageNumber
        })

        pdfApp.eventBus.on('metadataloaded', () => {
          onDocumentTitle(pdfApp.documentInfo?.Title || '')
        })
      })
    }
  }

  const handleIframeLoad = () => {
    darkSchemeRules = findDarkSchemeRules()
    applyTheme()
    injectToolbarControls()
    pdfload()
  }

  // Theme fix

  $: $activeTheme && applyTheme()

  const injectToolbarControls = () => {
    if (!iframe?.contentDocument) return

    if (showBackButton) {
      injectedControls.push(
        new IframeToolbarBackButton({
          target: document.body, // mounting to outside DOM, since it injects internally
          props: {
            iframe,
            onBack: navigateBack,
          },
        }),
      )
    }

    injectedControls.push(
      new IframeToolbarDarkModeButton({
        target: document.body, // mounting to outside DOM, since it injects internally
        props: {
          iframe,
          onToggle: () => {
            const newTheme = $activeTheme === 'dark' ? 'light' : 'dark'
            updateTheme(newTheme)
          },
        },
      }),
    )
  }

  const configureViewer = (event: CustomEvent<{ source: Window }>) => {
    if (event.detail?.source !== iframe?.contentWindow) {
      return
    }

    const options = (event.detail.source as any).PDFViewerApplicationOptions
    options.set('isEvalSupported', false)
    options.set('enableScripting', false)
  }

  document.addEventListener('webviewerloaded', configureViewer)

  onDestroy(() => {
    document.removeEventListener('webviewerloaded', configureViewer)
    injectedControls.forEach((component) => component.$destroy())
  })

  let darkSchemeRules: CSSMediaRule[] = []

  const findDarkSchemeRules = () => {
    const frameWindow = iframe.contentWindow as Window & typeof globalThis
    const found: CSSMediaRule[] = []

    const collect = (rules: CSSRuleList) => {
      for (const rule of Array.from(rules)) {
        if (rule instanceof frameWindow.CSSMediaRule && rule.media.mediaText.includes('prefers-color-scheme: dark')) {
          found.push(rule)
        } else if (rule instanceof frameWindow.CSSGroupingRule) {
          collect(rule.cssRules)
        }
      }
    }

    for (const sheet of Array.from(iframe.contentDocument.styleSheets)) {
      collect(sheet.cssRules)
    }

    return found
  }

  const applyTheme = () => {
    if (!iframe?.contentDocument) {
      return
    }

    iframe.contentDocument.documentElement.style.colorScheme = $activeTheme

    for (const rule of darkSchemeRules) {
      rule.media.mediaText = $activeTheme === 'dark' ? 'all' : 'not all'
    }
  }
</script>

<div class="container">
  <iframe
    bind:this="{iframe}"
    on:load="{handleIframeLoad}"
    class="viewer"
    src="static/pdfjs-5.5.207/web/viewer.html?file={file}#page={page_internal}"
    title="viewer"
  >
  </iframe>
</div>
