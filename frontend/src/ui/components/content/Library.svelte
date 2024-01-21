<style>
  @import '../../../media-queries.css';

  @media (--small-viewport) {
  }
</style>

<script lang="ts">
  import { onMount } from 'svelte'

  import BookGrid from './BookGrid.svelte'
  import { config } from '../../../config'
  import { getToken, setUsingAuth } from '../../../lib/localstorage'
  import ErrorMessage from '../error/ErrorMessage.svelte'
  import { createGetRequest } from '../../../lib/create-request'
  import { usingAuth } from '../../../stores/auth'

  export let directory: string = ''

  let unauthorized = false

  let items = []

  const loadDirectory = async (dir: string) => {
    const endpoint = directory ? `/item/${directory}` : `/mediaroot`

    try {
      const response = await fetch(...createGetRequest(endpoint))
      const data = await response.json()

      unauthorized = false
      items = data.children
    } catch (e) {
      //console.log(e)
      setUsingAuth(true)
      usingAuth.set(true)
      unauthorized = true
    }
  }

  $: loadDirectory(directory)

  onMount(async function () {
    await loadDirectory(directory)
  })
</script>

<main>
  {#if unauthorized}
    <ErrorMessage message="Unauthorized" />
  {:else}
    <BookGrid items="{items}" />
  {/if}
</main>
