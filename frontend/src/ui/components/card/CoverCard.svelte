<style>
  .container {
    width: 15rem;
    height: 20rem;
    overflow: hidden;
  }

  img {
    width: 100%;
    height: 100%;
    object-position: 50% 0;
    object-fit: cover;
  }

  .container.small {
    width: 10rem;
    height: 12rem;
  }

  .details.small {
    width: calc(10rem - 1rem);
    font-size: var(--font-xs);
  }

  .details {
    padding: 0.5rem;
    color: var(--text-color-light);
    font-size: var(--font-lg);
    font-weight: var(--weight-body);
    width: calc(15rem - 1rem);

    display: flex;
    flex-direction: row;
    justify-content: space-between;
  }

  .title {
    font-size: var(--font-title);
    font-weight: var(--weight-body);
    padding-left: 0.3rem;

    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  @media (--small-viewport) {
    .container {
      max-width: 80vw;
      width: 9rem;
      height: 11rem;
    }

    .details {
      width: calc(9rem - 1rem);
    }

    .container.small {
      width: 7rem;
      height: 9rem;
    }

    .details.small {
      width: calc(7rem - 1rem);
      font-size: var(--font-2xs);
    }
  }

  /* shimmer keyframes */
  @keyframes shimmer {
    0% {
      background-position: -200% 0;
    }
    100% {
      background-position: 200% 0;
    }
  }

  /* skeleton shimmer placeholder */
  .skeleton {
    width: 100%;
    height: 100%;
    background: linear-gradient(90deg, #f0f0f0 25%, #e0e0e0 37%, #f0f0f0 63%);
    background-size: 400% 100%;
    animation: shimmer 1.5s infinite;
    border-radius: var(--radius-sm);
  }

  .pin-container {
    position: relative;
  }
</style>

<script lang="ts">
  import { onMount } from 'svelte'
  import Card from './Card.svelte'
  import CollectionButton from './CollectionButton.svelte'
  import { activeCollectionId } from '../../../stores/collections'

  export let src = ''
  export let title = ''
  export let small = false
  export let itemId = ''
  export let showCollectionButton = false
  export let collectionButtonMode: 'toggle' | 'popover' = 'toggle'
  export let onShowModal: (() => void) | null = null

  let containerElement: HTMLDivElement
  let isVisible = false
  let loaded = false
  let observer: IntersectionObserver

  onMount(() => {
    if (!containerElement) return

    observer = new IntersectionObserver(
      ([entry]) => {
        if (entry.isIntersecting) {
          isVisible = true
          observer.disconnect()
        }
      },
      {
        rootMargin: '100px',
        threshold: 0.1,
      },
    )

    observer.observe(containerElement)

    return () => observer.disconnect()
  })

  const onLoad = () => {
    loaded = true
  }
</script>

<Card padding="{false}">
  <div class="pin-container">
    {#if showCollectionButton && itemId}
      <CollectionButton itemId="{itemId}" mode="{collectionButtonMode}" onShowModal="{onShowModal}" />
    {/if}
    <div bind:this="{containerElement}" class="container {small ? 'small' : ''}">
      {#if !loaded}
        <div class="skeleton"></div>
      {/if}
      {#if isVisible}
        <img src="{src}" alt="{title}" on:load="{onLoad}" style="display: {loaded ? 'block' : 'none'}" />
      {/if}
    </div>

    {#if title}
      <div class="details {small ? 'small' : ''}">
        <span title="{title}" class="title">{title}</span>
      </div>
    {/if}
  </div>
</Card>
