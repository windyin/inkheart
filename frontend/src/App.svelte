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
  import { Route, router, active } from 'tinro'

  import { Jumper } from 'svelte-loading-spinners'
  import { SvelteToast } from '@zerodevx/svelte-toast'

  import Main from './pages/main.svelte'
  import Info from './pages/info.svelte'
  import SideNav from './ui/nav/SideNav.svelte'
  import NavItem from './ui/nav/NavItem.svelte'
  import PdfReader from './pages/pdfreader.svelte'
  import Login from './pages/login.svelte'

  import { onMount } from 'svelte'
  import { initFirebase } from './lib/firebase'
  import { auth as authStore } from './stores/auth'
  import { setToken } from './lib/localstorage'
  import FullscreenReader from './pages/fullscreen-reader.svelte'

  $: loading = true

  $: logged_in = false

  $: show_sidebar = !(
    window.location.pathname.startsWith('/fullscreen') || window.location.pathname.startsWith('/embed')
  )

  onMount(() => {
    const { auth, onAuthStateChanged } = initFirebase()
    onAuthStateChanged(auth, authStore.set)
    onAuthStateChanged(auth, checkAuth)
  })

  const checkAuth = () => {
    console.log('check auth')
    return authStore.subscribe((user: any) => {
      console.log('authlog subscribe change', user)
      if (!user) {
        logged_in = false
        loading = false
        router.goto('/login')
      } else {
        logged_in = true
        user.getIdToken().then(function (idToken) {
          //console.log('idtoken', idToken)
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
          <NavItem path="{'/collections'}">Collections</NavItem>
        </SideNav>
      </div>
    {/if}
    <div class="content">
      <Route path="/" let:meta><Main /></Route>
      <Route path="/login" let:meta><Login /></Route>
      <Route path="/collections"><Info /></Route>

      <Route path="/fullscreen/:file/:filename" let:meta
        ><FullscreenReader file="{meta.params.file}" filename="{meta.params.file}" /></Route
      >
      <Route path="/embed/:file/:filename" let:meta
        ><FullscreenReader file="{meta.params.file}" filename="{meta.params.file}" /></Route
      >
      <Route path="/reader/:file/:filename" let:meta
        ><PdfReader file="{meta.params.file}" filename="{meta.params.file}" /></Route
      >

      <Route path="/fullscreen/:file" let:meta><FullscreenReader file="{meta.params.file}" /></Route>
      <Route path="/embed/:file" let:meta><FullscreenReader file="{meta.params.file}" /></Route>
      <Route path="/reader/:file" let:meta><PdfReader file="{meta.params.file}" /></Route>
      <Route path="/library/:item" let:meta><Main directory="{meta.params.item}" /></Route>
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
