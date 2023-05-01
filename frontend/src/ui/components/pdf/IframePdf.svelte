<style>
  @import '../../../media-queries.css';
  .container {
    height: 100%;
    width: 100%;
  }

  .viewer {
    width: 100%;
    height: 100%;
  }

  @media (--small-viewport) {
    .container {
      width: 100vw;
      height: calc(100vh - 10rem);
    }
  }
</style>

<script lang="ts">
  export let page = 1
  export let file
</script>

<div class="container">
  <iframe class="viewer" src="/pdfjs/web/viewer.html?file={file}#page={page}" title="viewer"> </iframe>
</div>
