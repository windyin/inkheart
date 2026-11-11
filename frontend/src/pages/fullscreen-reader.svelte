<style>
  main {
    width: 100vw;
    height: calc(100vh);
    height: calc(100dvh);

    display: flex;
    justify-content: center;
    box-sizing: border-box;
    overflow-y: hidden;
  }
</style>

<script lang="ts">
  import { useLocation } from 'svelte-navigator'
  import IframePdf from '../ui/components/pdf/IframePdf.svelte'
  import NativePdf from '../ui/components/pdf/NativePdf.svelte'
  import queryString from 'query-string'
  import { fileUrl } from '../utils/api'
  import { loadPageProgress, savePageProgress, legacyReaderActiveStore } from '../stores/reader'

  let location = useLocation()

  export let file = ''
  export let mode: 'fullscreen' | 'embed' = 'fullscreen'

  const getHashValue = (key: string) => {
    const matches = $location.hash.match(new RegExp(`${key}=([^&]*)`))
    return matches ? matches[1] : null
  }

  let page: string = (queryString.parse($location.search)['page'] as string) || getHashValue('page') || ''

  // Load saved progress if no explicit page in URL
  const savedPage = page ? null : loadPageProgress(file)
  let currentPage = parseInt(page) || savedPage || 1

  // Save reading progress when page changes
  $: if (currentPage && file) {
    savePageProgress(file, currentPage)
  }

</script>

<main>
  {#if $legacyReaderActiveStore}
    <IframePdf file="{fileUrl(file)}" bind:page="{currentPage}" showBackButton="{false}" />
  {:else}
    <NativePdf file="{fileUrl(file)}" fileId="{file}" bind:page="{currentPage}" mode="{mode}" />
  {/if}
</main>
