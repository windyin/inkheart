import { writable, derived, get, type Readable } from 'svelte/store'
import type { LibraryItem } from '../types/library-item'
import { createGetRequest } from './create-request'
import { apiUrl } from '../utils/api'
import { searchModeStore, type SearchMode } from '../stores/options'

export function createSearchManager() {
  const searchActive = writable(false)
  const searchResults = writable<LibraryItem[]>([])
  const searchFilter = writable('')
  const loadingSearch = writable(false)

  // Filter by type (file/dir/all)
  const filterByType = (items: LibraryItem[], mode: SearchMode) =>
    items.filter((it) => (mode === 'file' ? !it.is_dir : mode === 'dir' ? it.is_dir : true))

  // Client-side filtering of search results
  const filteredResults = derived(
    [searchResults, searchFilter, searchModeStore],
    ([$searchResults, $searchFilter, $searchMode]) => {
      const typeFiltered = filterByType($searchResults, $searchMode)
      return typeFiltered.filter((item) => {
        // Normalize both title and filter by removing special characters and converting to lowercase
        // This allows "My-Book.pdf" to match searches for "mybook" or "my book"
        const normalizedTitle = item.title.toLowerCase().replace(/[^\w\s]/g, '')
        const normalizedFilter = $searchFilter.toLowerCase().replace(/[^\w\s]/g, '')
        return normalizedTitle.includes(normalizedFilter)
      })
    }
  )

  const doSearch = async (query: string) => {
    const active = get(searchActive)

    if (!active) {
      // First time searching - fetch all results
      searchActive.set(true)
      loadingSearch.set(true)
      try {
        const response = await fetch(...createGetRequest(apiUrl('api/search')))
        if (response.ok) {
          const results: LibraryItem[] = await response.json()
          searchResults.set(results)
        }
        loadingSearch.set(false)
      } catch (error) {
        console.error('Search failed:', error)
        searchResults.set([])
        loadingSearch.set(false)
      }
    } else if (query === '') {
      // Clear search
      searchActive.set(false)
      searchResults.set([])
    }

    // Always update the filter
    searchFilter.set(query)
  }

  const onSearchChange = (e: Event) => {
    const target = e.target as HTMLInputElement
    doSearch(target.value)
  }

  const onSearch = (e: Event) => {
    const target = e.target as HTMLInputElement
    doSearch(target.value)
  }

  const onClear = () => {
    searchActive.set(false)
    searchResults.set([])
    searchFilter.set('')
  }

  return {
    searchActive,
    searchResults,
    searchFilter,
    loadingSearch,
    filteredResults,
    onSearchChange,
    onSearch,
    onClear,
  }
}
