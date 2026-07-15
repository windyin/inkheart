<style>
  .library {
    width: 100%;
    height: 100vh;

    display: grid;
    grid-template-rows: auto 1fr;
    grid-template-areas: 'header' 'content';
  }

  .header {
    grid-area: header;
  }

  .header-attached {
    position: absolute;
    width: 100%;
    background: var(--card-subtle-alpha);

    max-height: 60vh;
    overflow-y: scroll;

    box-shadow: var(--elevation-1);

    scrollbar-width: none;
  }

  .header-attached::-webkit-scrollbar {
    display: none;
  }

  .header-attached::after {
    content: '';
    position: sticky;
    bottom: 0;
    left: 0;
    right: 0;
    display: block;
    height: 2rem;
    margin-top: -2rem;
    background: linear-gradient(to top, rgba(0, 0, 0, 0.5), transparent);
    pointer-events: none;
  }

  .scrollbox {
    overflow-y: scroll;
    grid-area: content;
    position: relative;
  }

  .dim-overlay {
    position: absolute;
    inset: 0;
    background: rgba(0, 0, 0, 0.5);
    z-index: 5;
    cursor: pointer;
  }

  .loader {
    width: 100%;

    opacity: 0.6;

    margin: 2rem 0;

    display: flex;
    justify-content: center;
    align-items: center;
  }

  .mobile-title {
    display: none;

    position: relative;
    z-index: 10;

    height: 1.5rem;

    align-items: center;
    justify-content: left;
    padding: 1rem;
    margin-left: 1rem;

    background: var(--background);
    border-bottom: 2px solid var(--card-color);
  }

  .mobile-title h4 {
    margin: 0;
  }

  .mobile-title .back-button {
    display: flex;
    align-items: center;
    margin-right: 1rem;
    cursor: pointer;
  }

  .no-results {
    padding: 3rem;
    color: var(--text-color-light);
    opacity: 0.6;
    font-size: var(--font-lg);
  }

  @media (--medium-viewport) {
    .mobile-title {
      display: flex;
    }
  }

  @media (--small-viewport) {
    .library {
      height: calc(100vh - 3.5rem);
    }

    .mobile-title {
      display: flex;
    }
  }
</style>

<script lang="ts">
  import { onMount } from 'svelte'
  import { sortModeStore, sortPropStore } from '../../../../stores/options'

  import { SyncLoader } from 'svelte-loading-spinners'
  import BookGrid from './BookGrid.svelte'
  import ErrorMessage from '../../error/ErrorMessage.svelte'
  import { createGetRequest } from '../../../../lib/create-request'
  import LibraryHeader from './LibraryHeader.svelte'
  import type { LibraryItem, AncestorRecord } from '../../../../types/library-item'
  import SearchResults from './search/SearchResults.svelte'
  import { useNavigate } from 'svelte-navigator'
  import { apiUrl } from '../../../../utils/api'
  import { createSearchManager } from '../../../../lib/search'
  import { setFolderScope, setGlobalScope } from '../../../../stores/search-scope'
  import LeftChevron from '../../../icons/LeftChevron.svelte'

  export let directory: string = ''

  const navigate = useNavigate()
  const { searchActive, loadingSearch, filteredResults, onSearchChange, onClear } = createSearchManager()

  let unauthorized = false
  $: loadingLibrary = false

  let title = ''
  let items: LibraryItem[] = []
  let ancestors: AncestorRecord[] = []

  const sortableProps = [
    { key: 'title', display: 'name' },
    { key: 'last_modified', display: 'modified' },
    { key: 'created', display: 'created' },
  ]

  const sortItems = (items: LibraryItem[], order: 'asc' | 'dsc', prop: string) => {
    items.sort((a, b) => {
      if (order === 'asc') {
        return a[prop] < b[prop] ? -1 : a[prop] > b[prop] ? 1 : 0
      } else {
        // 'desc' order
        return b[prop] < a[prop] ? -1 : b[prop] > a[prop] ? 1 : 0
      }
    })

    return items
  }

  $: sorted = (() => {
    const dirs = sortItems(
      items.filter((d) => d.is_dir),
      $sortModeStore,
      $sortPropStore,
    )

    const books = sortItems(
      items.filter((d) => !d.is_dir),
      $sortModeStore,
      $sortPropStore,
    )

    return [...dirs, ...books]
  })()

  const loadDirectory = async (dir: string) => {
    const endpoint = directory ? apiUrl(`api/item/${directory}`) : apiUrl('api/mediaroot')

    try {
      loadingLibrary = true
      const response = await fetch(...createGetRequest(endpoint))
      const data = await response.json()

      unauthorized = false
      items = data.children
      ancestors = data.ancestors ?? []
      title = data.title === 'media' ? '' : data.title
      loadingLibrary = false

      if (directory && title) {
        setFolderScope(directory, title)
      } else {
        setGlobalScope()
      }
    } catch (e) {
      loadingLibrary = false
      unauthorized = true
      ancestors = []
    }
  }

  $: loadDirectory(directory)

  onMount(async () => {
    await loadDirectory(directory)
  })

  const scrollRevealDistance = 200
  let lastScrollPosition = 0
  let lowerScrollBound = 0
  let showToolbar = true

  let scrollbox: HTMLDivElement

  const onScroll = (e) => {
    let currentScrollposition = scrollbox.scrollTop
    const scrollDistance = lowerScrollBound - currentScrollposition

    if (currentScrollposition > lastScrollPosition) {
      showToolbar = false
      lowerScrollBound = currentScrollposition
    } else if (scrollDistance > scrollRevealDistance || currentScrollposition === 0) {
      showToolbar = true
      lowerScrollBound = currentScrollposition
    }
    lastScrollPosition = currentScrollposition
  }

  const resetToolbar = () => {
    if (scrollbox.scrollTop === scrollbox.scrollHeight - scrollbox.offsetHeight) {
      scrollbox.scrollTop = scrollbox.scrollTop - 200
    }
    showToolbar = true
  }

  const handleBackButton = () => {
    if (ancestors.length === 0) {
      navigate(-1)
      return
    }

    const parent = ancestors[ancestors.length - 1]

    if (ancestors.length === 1) {
      navigate('/')
    } else {
      navigate(`/library/${parent.id}`)
    }
  }
</script>

<div class="library">
  {#if unauthorized}
    <ErrorMessage message="Unauthorized" />
  {:else}
    <!--<div class="toolbar">
        <SortButton></SortButton>
      </div>-->
    <div class="header">
      {#if title}
        <div class="mobile-title">
          <!-- svelte-ignore a11y-click-events-have-key-events -->
          <div class="back-button" on:click="{handleBackButton}" role="button" tabindex="-1">
            <LeftChevron primaryColor="var(--text-color-default)" height="1.4rem"></LeftChevron>
          </div>
          <h4>{title}</h4>
        </div>
      {/if}
      <LibraryHeader
        title="{title}"
        currentFolderId="{directory}"
        ancestors="{ancestors}"
        sortableProps="{sortableProps}"
        onSearchChange="{onSearchChange}"
        onClear="{onClear}"
        onHandle="{resetToolbar}"
        onBack="{handleBackButton}"
        bind:showToolbar="{showToolbar}"
      >
        <div class="header-attached">
          {#if $loadingSearch}
            <div class="loader">
              <SyncLoader size="5" color="var(--button-primary)" unit="rem" duration="1s" />
            </div>
          {:else if $searchActive && $filteredResults.length === 0}
            <div class="no-results">
              <span>No results found</span>
            </div>
          {:else}
            <SearchResults results="{$filteredResults}"></SearchResults>
          {/if}
        </div>
      </LibraryHeader>
    </div>

    <div bind:this="{scrollbox}" class="scrollbox" on:scroll="{onScroll}">
      {#if loadingLibrary}
        <div class="loader">
          <SyncLoader size="5" color="var(--button-primary)" unit="rem" duration="1s" />
        </div>
      {:else}
        <BookGrid items="{sorted}" />
      {/if}

      {#if $searchActive}
        <!-- svelte-ignore a11y-click-events-have-key-events a11y-no-static-element-interactions -->
        <div class="dim-overlay" on:click="{onClear}"></div>
      {/if}
    </div>
  {/if}
</div>
