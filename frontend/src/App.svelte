<style>
  .container {
    display: flex;
    flex-wrap: wrap;
  }

  .sidebar {
    height: 100%;
  }

  .content {
    flex: 1;
  }

  .loader-container {
    display: flex;
    width: 100%;
    height: 100vh;
    justify-content: center;
    align-items: center;
  }
</style>

<script lang="ts">
  import { Router, Link, Route, useNavigate } from 'svelte-navigator'

  import { Jumper } from 'svelte-loading-spinners'
  import { SvelteToast } from '@zerodevx/svelte-toast'

  import Main from './pages/main.svelte'
  import SideNav from './ui/nav/SideNav.svelte'
  import NavItem from './ui/nav/NavItem.svelte'
  import PdfReader from './pages/pdfreader.svelte'
  import Login from './pages/login.svelte'

  import { onMount } from 'svelte'
  import { initFirebase } from './lib/firebase'
  import { auth as authStore, usingAuth } from './stores/auth'
  import { setToken, setUsingAuth } from './lib/localstorage'
  import FullscreenReader from './pages/fullscreen-reader.svelte'
  import { get } from 'svelte/store'

  export let useAuth = false

  const navigate = useNavigate()

  $: loading = true

  $: logged_in = false

  $: show_sidebar = !(
    window.location.pathname.startsWith('/fullscreen') || window.location.pathname.startsWith('/embed')
  )

  onMount(() => {
    usingAuth.subscribe(() => {
      if (get(usingAuth)) {
        const { auth, onAuthStateChanged } = initFirebase()
        onAuthStateChanged(auth, authStore.set)
        onAuthStateChanged(auth, checkAuth)
      } else {
        loading = false
        logged_in = true
      }
    })
    usingAuth.set(useAuth)
    setUsingAuth(get(usingAuth))
  })

  const checkAuth = () => {
    return authStore.subscribe((user: any) => {
      if (!user) {
        logged_in = false
        loading = false
        navigate('/login')
      } else {
        logged_in = true
        user.getIdToken().then(function (idToken) {
          setToken(idToken)
          loading = false
        })
      }
    })
  }
</script>

<div class="container">
  {#if !loading}
    {#if logged_in && show_sidebar}
      <div class="sidebar">
        <SideNav>
          <NavItem path="{'/'}">Files</NavItem>
        </SideNav>
      </div>
    {/if}
    <div class="content">
      <Route path="/"><Main /></Route>
      <Route path="/login"><Login /></Route>

      <Route path="/fullscreen/:file" let:params>
        <FullscreenReader file="{params.file}" /></Route
      >
      <Route path="/embed/:file" let:params><FullscreenReader file="{params.file}" /></Route>
      <Route path="/reader/:file" let:params>
        <PdfReader file="{params.file}" />
      </Route>
      <Route path="/library/:item" let:params>
        <Main directory="{params.item}" />
      </Route>
    </div>
  {:else}
    <div class="loader-container">
      <div class="loader">
        <Jumper size="10" color="var(--button-primary)" unit="rem" duration="1s" />
      </div>
    </div>
  {/if}
  <SvelteToast />
</div>
