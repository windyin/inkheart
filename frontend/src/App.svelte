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

  import Main from './pages/main.svelte'
  import Info from './pages/info.svelte'
  import SideNav from './ui/nav/SideNav.svelte'
  import NavItem from './ui/nav/NavItem.svelte'
  import PdfReader from './pages/pdfreader.svelte'

  import { onMount } from 'svelte'
  import { initFirebase } from './lib/firebase'
  import { auth as authStore } from './stores/auth'
  import Login from './pages/login.svelte'

  $: auth_wait_done = false

  onMount(() => {
    const { auth, onAuthStateChanged } = initFirebase()
    onAuthStateChanged(auth, authStore.set)
    setTimeout(() => {
      auth_wait_done = true
    }, 1000)
  })

  $: {
    if (auth_wait_done) {
      checkAuth()
    }
  }

  const checkAuth = () => {
    return authStore.subscribe((user) => {
      if (!user) {
        router.goto('/login')
      }
    })
  }
</script>

<div class="container">
  {#if auth_wait_done}
    <div class="sidebar">
      <SideNav>
        <NavItem path="{'/'}">Files</NavItem>
        <NavItem path="{'/collections'}">Collections</NavItem>
      </SideNav>
    </div>
    <div class="content">
      <Route path="/" let:meta><Main /></Route>
      <Route path="/login" let:meta><Login /></Route>
      <Route path="/collections"><Info /></Route>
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
</div>
