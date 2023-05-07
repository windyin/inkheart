<style>
  @import '../../../media-queries.css';

  @media (--small-viewport) {
  }
</style>

<script lang="ts">
  import { onMount } from 'svelte'

  import BookGrid from './BookGrid.svelte'
  import { config } from '../../../config'
  import { getToken } from '../../../lib/localstorage'
  import ErrorMessage from '../error/ErrorMessage.svelte'
  let { api_base_url } = config

  export let directory: string = ''

  let unauthorized = false

  let items = []

  const loadDirectory = async (dir: string) => {
    const endpoint = directory ? `${api_base_url}/item/${directory}` : `${api_base_url}/mediaroot`

    try {
      const response = await fetch(endpoint, {
        method: 'get',
        headers: new Headers({
          Authorization: 'Bearer ' + getToken(),
        }),
      })
      const data = await response.json()

      unauthorized = false
      items = data.children
    } catch (e) {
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
    <ErrorMessage message="User not whitelisted" />
  {:else}
    <BookGrid items="{items}" />
  {/if}
</main>
