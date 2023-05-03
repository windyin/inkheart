<style>
  @import '../media-queries.css';
  main {
    width: 100vw;
    height: calc(100vh);

    display: flex;
    justify-content: center;
    box-sizing: border-box;
    overflow-y: hidden;
  }

  .toolbar {
    position: fixed;
    right: 2rem;
    bottom: 1.5rem;

    display: flex;
    flex-direction: row;
    justify-content: space-evenly;
    align-items: center;

    font-size: 1.2rem;
    font-weight: 600;
  }

  .toolbar > a div {
    background-color: var(--foreground);
    margin: 0.5rem;
    padding: 0.1rem 0.3rem;
    border-radius: 0.5rem;
    color: var(--text-color-light);
  }

  .toolbar > a {
    cursor: pointer;
  }
</style>

<script lang="ts">
  import { router } from 'tinro'

  import { toast } from '@zerodevx/svelte-toast'

  import IframePdf from '../ui/components/pdf/IframePdf.svelte'
  import { copyTextToClipboard } from '../lib/copy-to-clipboard'

  export let file = ''
  export let filename = 'Inkheart'

  //console.log('file', file)

  const getHashValue = (key: string) => {
    var matches = router.location.hash.get().match(new RegExp(key + '=([^&]*)'))
    return matches ? matches[1] : null
  }

  let page: string = (router.location.query.get('page') as string) || getHashValue('page') || ''
  //let file: string = router.location.query.get('file') as string
  //console.log(page)
</script>

<svelte:head>
  <title>{filename}</title>
</svelte:head>
<main>
  <IframePdf file="{`/file/${file}`}" page="{parseInt(page)}" />
</main>
