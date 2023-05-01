<style>
  @import '../media-queries.css';
  main {
    max-width: calc(100vw - 5rem);
    height: calc(100% - 0.5rem);

    display: flex;
    justify-content: center;
    padding: 0.5rem;
    box-sizing: border-box;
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

  @media (--small-viewport) {
    main {
      width: 100vw;
    }
  }
</style>

<script lang="ts">
  import { router } from 'tinro'

  export let file = ''

  console.log('file', file)

  const getHashValue = (key: string) => {
    var matches = router.location.hash.get().match(new RegExp(key + '=([^&]*)'))
    return matches ? matches[1] : null
  }

  let page: string = (router.location.query.get('page') as string) || getHashValue('page') || ''
  //let file: string = router.location.query.get('file') as string
  console.log(page)
  import IframePdf from '../ui/components/pdf/IframePdf.svelte'
</script>

<main>
  <IframePdf file="{`/file/${file}`}" page="{parseInt(page)}" />
  <div class="toolbar">
    <a href="/pdfjs/web/viewer.html?file={file}#page={page}" data-tinro-ignore
      ><div class="openMozviewer">Fullscreen</div></a
    >

    <a href="/pdfjs/web/viewer.html?file={file}#page={page}"><div class="copyEmbedLink">Embed</div></a>
  </div>
</main>
