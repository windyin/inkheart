<script lang="ts">
  import LegacyReaderNotice from '../ui/components/onboarding/LegacyReaderNotice.svelte'
  import { useLocation } from 'svelte-navigator'
  import { get } from 'svelte/store'
  import queryString from 'query-string'
  import { nativeReaderSupported, legacyReaderNoticeShownStore, openInNewTabStore } from '../stores/reader'
  import { openOrActivate, openPreview, setEntryPage } from '../stores/tabs'

  export let file = ''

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

  const entryFileId = file
  const entryPage = parseInt(page) || null
  const entryTitle = $location.state?.previewTitle || ''

  if (entryPage) {
    setEntryPage(entryFileId, entryPage)
  }

  if ($location.state?.forceNewTab || get(openInNewTabStore)) {
    openOrActivate(entryFileId, entryTitle)
  } else {
    openPreview(entryFileId, entryTitle)
  }
</script>

<LegacyReaderNotice bind:open="{noticeOpen}" />
