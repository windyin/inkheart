<style>
  @import '../../../media-queries.css';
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
  export let page = 1
  export let file
</script>

<div class="container">
  <iframe class="viewer" src="/static/pdfjs/web/viewer.html?file={file}#page={page}" title="viewer"> </iframe>
</div>
