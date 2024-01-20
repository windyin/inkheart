<script>
  import { Router } from 'svelte-navigator'
  import App from './App.svelte'

  export let useAuth = false
</script>

<Router>
  <App useAuth="{useAuth}"></App>
</Router>
