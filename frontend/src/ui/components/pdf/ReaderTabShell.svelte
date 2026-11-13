<style>
  .reader-tab-shell {
    position: relative;
    height: 100%;
  }

  .reader-tab-shell.hidden {
    display: none;
  }
</style>

<script lang="ts">
  import { onDestroy } from 'svelte'
  import { useLocation } from 'svelte-navigator'
  import ReaderTab from './ReaderTab.svelte'
  import { openTabs, activeTabId, type TabEntry } from '../../../stores/tabs'
  import { setReaderContext, clearReaderContext } from '../../../stores/reader-context'
  import { navigateBack } from '../../../lib/app-history'
  import { legacyReaderActiveStore } from '../../../stores/reader'

  const location = useLocation()

  const MOUNTED_CAP = 8

  let mountedIds: string[] = []

  const mountActiveTab = (activeId: string | null, tabs: TabEntry[]) => {
    const open = new Set(tabs.map((tab) => tab.fileId))
    let next = mountedIds.filter((id) => open.has(id))

    if (activeId && open.has(activeId)) {
      next = [...next.filter((id) => id !== activeId), activeId]
    }

    if (next.length > MOUNTED_CAP) {
      next = next.slice(next.length - MOUNTED_CAP)
    }

    mountedIds = next
  }

  $: onReader = $location.pathname.startsWith('/reader/')

  // Tabs mount only while visible, since pdf.js sizes pages from its container.
  $: if (onReader) {
    mountActiveTab($activeTabId, $openTabs)
  }

  let mountedReaderIsLegacy = $legacyReaderActiveStore

  // Unmount hidden tabs to prevent zero-size reader loads.
  $: if ($legacyReaderActiveStore !== mountedReaderIsLegacy) {
    mountedReaderIsLegacy = $legacyReaderActiveStore
    mountedIds = onReader && $activeTabId ? mountedIds.filter((id) => id === $activeTabId) : []
  }

  $: activeTab = $openTabs.find((tab) => tab.fileId === $activeTabId) ?? null

  $: if (onReader && activeTab) {
    setReaderContext({ title: activeTab.title, onBack: navigateBack })
  }

  $: if (!onReader) {
    clearReaderContext()
  }

  onDestroy(clearReaderContext)
</script>

<div class="reader-tab-shell" class:hidden="{!onReader}">
  {#each $openTabs.filter((tab) => mountedIds.includes(tab.fileId)) as tab (tab.fileId)}
    <ReaderTab fileId="{tab.fileId}" title="{tab.title}" active="{tab.fileId === $activeTabId}" />
  {/each}
</div>
