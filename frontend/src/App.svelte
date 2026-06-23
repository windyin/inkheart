<style>
  .container {
    display: grid;
    grid-template-columns: auto 1fr;
    grid-template-areas: 'sidebar main';

    height: 100%;
  }

  .container.loading {
    display: flex;
    justify-content: center;
  }

  .sidebar {
    grid-area: sidebar;
    height: 100%;
  }

  .content {
    grid-area: main;
  }

  .loader-container {
    display: flex;
    width: 100%;
    height: 100%;
    justify-content: center;
    align-items: center;
  }

  .hamburger {
    grid-area: header;
    z-index: 50;

    display: none;
    justify-content: space-between;
    width: 100%;
    height: 3.5rem;

    padding-left: 0.5rem;

    background: var(--foreground);
    box-shadow: var(--elevation-2);
  }

  h2 {
    display: block;
    margin-right: 2em;
    font-size: var(--font-lg);
    line-height: 1.15rem;
  }

  .overlay {
    display: none;
  }

  .overlay.show {
    grid-area: main;
    position: fixed;
    top: 0;
    left: 0;
    width: 100vw;
    height: 100%;

    background: black;
    opacity: 0.5;

    z-index: 50;

    display: none;
  }

  .nav-item-wrapper {
    flex-shrink: 0;
  }

  .scroll-container {
    overflow-y: auto;
    overflow-x: hidden;
    flex: 1 1 0;
    min-height: 0;
  }

  .scroll-container::-webkit-scrollbar {
    width: 0.5rem;
  }

  .scroll-container::-webkit-scrollbar-track {
    background: transparent;
  }

  .scroll-container::-webkit-scrollbar-thumb {
    background: var(--card-subtle);
    border-radius: var(--radius-sm);
  }

  .scroll-container::-webkit-scrollbar-thumb:hover {
    background: var(--text-color-light);
  }

  @media (--small-viewport) {
    .container {
      grid-template-columns: auto 1fr;
      grid-template-rows: auto 1fr;
      grid-template-areas: 'header header' 'sidebar main';
    }

    .hamburger {
      display: flex;
    }

    .overlay.show {
      display: block;
    }
  }
</style>

<script lang="ts">
  import { Router, Link, Route, useNavigate, useLocation } from 'svelte-navigator'

  import { Jumper } from 'svelte-loading-spinners'
  import { SvelteToast } from '@zerodevx/svelte-toast'

  import Main from './pages/main.svelte'
  import SideNav from './ui/nav/SideNav.svelte'
  import NavItem from './ui/nav/NavItem.svelte'
  import PinnedFolders from './ui/nav/PinnedFolders.svelte'
  import Collections from './ui/nav/Collections.svelte'
  import PdfReader from './pages/pdfreader.svelte'
  import CollectionPage from './pages/collection.svelte'
  import Login from './pages/login.svelte'
  import TelemetryBanner from './ui/components/banner/TelemetryBanner.svelte'

  import { onMount } from 'svelte'
  import { initFirebase } from './lib/firebase'
  import { auth as authStore, usingAuth } from './stores/auth'
  import { setToken, setUsingAuth } from './lib/localstorage'
  import FullscreenReader from './pages/fullscreen-reader.svelte'
  import { Hamburger } from 'svelte-hamburgers'
  import { createGetRequest } from './lib/create-request'
  import { apiUrl } from './utils/api'
  import { initTextIndexToast } from './services/text-index-toast'

  export let useAuth = false

  const navigate = useNavigate()
  const location = useLocation()

  $: loading = true

  $: logged_in = false

  $: show_sidebar = !($location.pathname.startsWith('/fullscreen') || $location.pathname.startsWith('/embed'))

  let sidebarOpen: boolean
  let showTelemetryBanner = false

  interface UserSettingsResponse {
    telemetry_enabled: boolean
    telemetry_banner_shown: boolean
    telemetry_config_override: boolean
  }

  const checkTelemetryBanner = async () => {
    try {
      const response = await fetch(...createGetRequest(apiUrl('api/settings')))
      if (response.ok) {
        const data: UserSettingsResponse = await response.json()
        // Show banner if it hasn't been shown yet and telemetry is not overridden by config
        showTelemetryBanner = !data.telemetry_banner_shown && !data.telemetry_config_override
      }
    } catch (e) {
      console.error('Failed to check telemetry banner status:', e)
    }
  }

  const handleBannerClose = () => {
    showTelemetryBanner = false
  }

  onMount(() => {
    usingAuth.set(useAuth)
    setUsingAuth($usingAuth)

    if ($usingAuth) {
      const { auth, onAuthStateChanged } = initFirebase()
      onAuthStateChanged(auth, authStore.set)
      onAuthStateChanged(auth, checkAuth)
    } else {
      loading = false
      logged_in = true
      checkTelemetryBanner()
      initTextIndexToast()
    }
  })

  const checkAuth = () => {
    return authStore.subscribe((user) => {
      if (!user) {
        logged_in = false
        loading = false
        navigate('/login')
      } else {
        logged_in = true
        user.getIdToken().then((idToken) => {
          setToken(idToken)
          loading = false
          checkTelemetryBanner()
          initTextIndexToast()
        })
      }
    })
  }
</script>

<div class="container" class:loading="{loading}">
  {#if !loading}
    <div class="overlay" class:show="{sidebarOpen}"></div>
    <div class="hamburger" class:open="{sidebarOpen}">
      <Hamburger
        bind:open="{sidebarOpen}"
        type="spin"
        --layer-width="2rem"
        --layer-height="0.2rem"
        --color="var(--text-color-light)"
      />
      <h2 class="test">Inkheart</h2>
    </div>
    {#if logged_in && show_sidebar}
      <div class="sidebar">
        <SideNav bind:open="{sidebarOpen}" let:isOpen>
          {#if isOpen}
            <div class="nav-item-wrapper">
              <NavItem path="{'/'}">Files</NavItem>
            </div>
            <div class="scroll-container">
              <PinnedFolders />
              <Collections />
            </div>
          {/if}
        </SideNav>
      </div>
    {/if}
    <div class="content">
      <Route path="/"><Main /></Route>
      <Route path="/login"><Login /></Route>

      <Route path="/fullscreen/:file" let:params>
        <FullscreenReader file="{params.file}" /></Route
      >
      <Route path="/embed/:file" let:params>
        <FullscreenReader file="{params.file}" />
      </Route>
      <Route path="/reader/:file" let:params>
        <PdfReader file="{params.file}" />
      </Route>
      <Route path="/collection/:id" let:params>
        <CollectionPage collectionId="{params.id}" />
      </Route>
      <Route path="/library/:item" let:params>
        <Main directory="{params.item}" />
      </Route>
    </div>
    {#if showTelemetryBanner && logged_in}
      <TelemetryBanner on:close="{handleBannerClose}" />
    {/if}
  {:else}
    <div class="loader-container">
      <div class="loader">
        <Jumper size="10" color="var(--button-primary)" unit="rem" duration="1s" />
      </div>
    </div>
  {/if}
  <SvelteToast />
</div>
