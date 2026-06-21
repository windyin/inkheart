<style>
  .menu-row {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-top: 0.5rem;
    margin-bottom: 0.5rem;
    padding-left: 0.8rem;
    cursor: pointer;
  }

  .menu-icon {
    width: 1.6rem;
    height: 1.6rem;
    font-size: var(--font-2xl);
    color: var(--button-secondary);
    display: flex;
    align-items: center;
    padding: 0.1rem;
    margin-left: 0.6rem;
    margin-right: 0.6rem;
    cursor: pointer;
    position: relative;
  }

  .icon-wrapper {
    position: absolute;
    top: 0;
    left: 0;
  }

  .checkmark-icon {
    color: var(--button-primary);
  }
</style>

<script lang="ts">
  import Icon from '@iconify/svelte'
  import { startIndexer } from '../../../../../services/indexer-service'
  import { IndexerWatcher } from '../../../../../services/indexer-watcher'
  import { onMount, onDestroy } from 'svelte'
  import { Circle } from 'svelte-loading-spinners'
  import { fade } from 'svelte/transition'
  import { get } from 'svelte/store'

  let indexerRunning = false
  let showCheckmark = false
  let clickable = true
  let checkmarkTimeout: ReturnType<typeof setTimeout> | null = null
  let unsubscribe = () => {}

  // Helper to subscribe watcher with 500ms delay (avoid race condition)
  const subscribeWatcherWithDelay = () => {
    setTimeout(async () => {
      await IndexerWatcher.start()
      unsubscribe = IndexerWatcher.subscribe((running: boolean) => {
        if (!running) {
          unsubscribe()
          indexerRunning = false
          showCheckmark = true
          checkmarkTimeout = setTimeout(() => {
            showCheckmark = false
            clickable = true
            checkmarkTimeout = null
          }, 1000) // Show checkmark for 1000ms
        }
      })
    }, 500)
  }

  onMount(() => {
    const initialRunning = get(IndexerWatcher)
    if (initialRunning) {
      indexerRunning = true
      clickable = false
      unsubscribe = IndexerWatcher.subscribe((running: boolean) => {
        if (!running) {
          unsubscribe()
          indexerRunning = false
          showCheckmark = true
          checkmarkTimeout = setTimeout(() => {
            showCheckmark = false
            clickable = true
            checkmarkTimeout = null
          }, 1000)
        }
      })
    }
  })

  const handleClick = async () => {
    if (!clickable) return

    clickable = false
    showCheckmark = false
    indexerRunning = true

    await startIndexer()
    subscribeWatcherWithDelay()
  }

  onDestroy(() => {
    unsubscribe()
    if (checkmarkTimeout) clearTimeout(checkmarkTimeout)
  })
</script>

<div
  class="menu-row"
  on:click="{handleClick}"
  on:keyup="{(e) => {
    if (e.key === 'Enter' || e.key === ' ') handleClick()
  }}"
  role="button"
  tabindex="0"
>
  <div class="menu-text">Re-index</div>
  <div class="menu-icon">
    {#if indexerRunning}
      <div class="icon-wrapper" transition:fade="{{ duration: 100 }}">
        <Circle size="1.4" unit="rem" color="var(--button-primary)" />
      </div>
    {/if}

    {#if showCheckmark}
      <div class="icon-wrapper checkmark-icon" transition:fade="{{ duration: 300 }}">
        <Icon icon="ic:baseline-check" />
      </div>
    {/if}

    {#if !indexerRunning && !showCheckmark}
      <div class="icon-wrapper" transition:fade="{{ duration: 100 }}">
        <Icon icon="ic:baseline-refresh" />
      </div>
    {/if}
  </div>
</div>
