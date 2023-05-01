<style>
  @import '../../../media-queries.css';
  .container {
    width: 100%;
    height: 100%;
  }

  @media (--small-viewport) {
  }
</style>

<script lang="ts">
  import { onMount } from 'svelte'

  import BookGrid from './BookGrid.svelte'
  import { config } from '../../../config'
  let { api_base_url } = config

  export let directory: string = ''

  let items = []

  const loadDirectory = async (dir: string) => {
    const endpoint = directory ? `${api_base_url}/item/${directory}` : `${api_base_url}/mediaroot`
    console.log('endpoint', endpoint)

    const response = await fetch(endpoint)
    const data = await response.json()
    console.log(data)
    items = data.children
  }

  $: loadDirectory(directory)

  onMount(async function () {
    await loadDirectory(directory)
  })
</script>

<main>
  <BookGrid items="{items}" />
</main>
