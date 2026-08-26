<style>
  .rail {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
    margin-top: 8px;
    text-align: left;
  }

  .rail-logo {
    width: 36px;
    height: 36px;
    display: block;
    margin-bottom: 0.5rem;
  }

  .rail-icon {
    all: unset;
    cursor: pointer;
    width: 32px;
    height: 32px;
    border-radius: var(--radius-sm);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--text-color-light);
    font-size: var(--font-md);
    transition:
      color 0.1s,
      background-color 0.1s;
  }

  .rail-icon:hover {
    background: var(--card-color);
    color: var(--text-color-default);
  }

  .rail-icon:focus-visible {
    box-shadow: var(--focus-ring);
  }

  .rail-icon.active {
    background: var(--foreground);
    color: var(--text-color-default);
  }
</style>

<script lang="ts">
  import { useNavigate, useLocation } from 'svelte-navigator'
  import Icon from '@iconify/svelte'
  import RailOpenDocuments from './RailOpenDocuments.svelte'
  import RailPinnedFolders from './RailPinnedFolders.svelte'
  import RailCollections from './RailCollections.svelte'

  const navigate = useNavigate()
  const location = useLocation()

  $: currentPath = $location.pathname

  const goHome = () => {
    navigate('/')
  }
</script>

<div class="rail">
  <img class="rail-logo" src="static/logo.svg" alt="Inkheart" />

  <button class="rail-icon" class:active="{currentPath === '/'}" on:click="{goHome}" aria-label="Files" title="Files">
    <Icon icon="mdi:folder-outline" />
  </button>

  <RailOpenDocuments />
  <RailPinnedFolders />
  <RailCollections />
</div>
