<style>
  @import '../../../media-queries.css';
  .container {
    height: 100%;
    width: 80%;
  }

  @media (--small-viewport) {
    .container {
      width: 100vw;
      height: calc(100vh - 10rem);
    }
  }
</style>

<script lang="ts">
</script>

<div class="container">
  <div id="adobe-dc-view"></div>
  <script src="https://documentservices.adobe.com/view-sdk/viewer.js"></script>
  <script type="text/javascript">
    document.addEventListener('adobe_dc_view_sdk.ready', function () {
      var adobeDCView = new AdobeDC.View({ clientId: '224d20987e564ea7a6f7f0bedaa546ef', divId: 'adobe-dc-view' })
      var previewFilePromise = adobeDCView.previewFile(
        {
          content: { location: { url: '/D%26D%205e%20-%20Candlekeep%20Mysteries.pdf' } },
          metaData: { fileName: 'Bodea Brochure.pdf' },
        },
        { defaultViewMode: 'FIT_WIDTH' }
      )

      let page = window.location.hash.substring(1)

      //console.log(page.split('=')[1])

      setTimeout(() => {
        if (page) {
          previewFilePromise.then((adobeViewer) => {
            adobeViewer.getAPIs().then((apis) => {
              apis
                .gotoLocation(parseInt(page), 0, 0)
                .then(() => console.log('Success'))
                .catch((error) => console.log(error))
            })
          })
        }
      }, 8000)
    })
  </script>
</div>
