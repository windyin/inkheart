<script>
  import { Router } from 'svelte-navigator'
  import App from './App.svelte'

  export let useAuth = false
  export let basepath = '/' // Add this
</script>

<Router basepath="{basepath}">
  <!-- Add basepath here -->
  <App useAuth="{useAuth}"></App>
</Router>
