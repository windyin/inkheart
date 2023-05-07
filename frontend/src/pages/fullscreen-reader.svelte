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
</style>

<script lang="ts">
  import { router } from 'tinro'

  import IframePdf from '../ui/components/pdf/IframePdf.svelte'

  export let file = ''

  const getHashValue = (key: string) => {
    var matches = router.location.hash.get().match(new RegExp(key + '=([^&]*)'))
    return matches ? matches[1] : null
  }

  let page: string = (router.location.query.get('page') as string) || getHashValue('page') || ''
</script>

<main>
  <IframePdf file="{`/file/${file}`}" page="{parseInt(page)}" />
</main>
