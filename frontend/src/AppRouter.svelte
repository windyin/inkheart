<script>
  import { Router } from 'svelte-navigator'
  import App from './App.svelte'

  export let useAuth = false
  let url = window.location.origin
</script>

<Router url="{url}">
  <App useAuth="{useAuth}"></App>
</Router>
