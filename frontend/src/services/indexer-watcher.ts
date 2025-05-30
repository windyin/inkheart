// src/stores/IndexerWatcher.ts
import { writable } from 'svelte/store'

const createIndexerWatcher = () => {
  const { subscribe, set } = writable(false)
  let intervalId: ReturnType<typeof setInterval> | null = null

  const checkIndexer = async (): Promise<boolean> => {
    // Replace this with your actual logic
    const res = await fetch('/api/is-indexer-running')
    const { running } = await res.json()
    return running
  }

  const start = () => {
    if (intervalId) {
      return
    }

    const poll = async () => {
      try {
        const isRunning = await checkIndexer()
        set(isRunning)

        if (!isRunning) stop()
      } catch (err) {
        console.error('Indexer check failed', err)
        stop()
        set(false)
      }
    }

    // Start immediately and then poll every 2s
    poll()
    intervalId = setInterval(poll, 2000)
  }

  const stop = () => {
    if (intervalId) {
      clearInterval(intervalId)
      intervalId = null
    }
  }

  return {
    subscribe,
    start,
    stop,
  }
}

export const IndexerWatcher = createIndexerWatcher()
