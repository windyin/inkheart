<style>
  .body {
    width: 50rem;
    max-width: 90vw;
    max-height: 80vh;
    max-height: 80dvh;
    background: var(--card-subtle);
    border: 1px solid var(--card-contrast);
    border-radius: var(--radius-sm);
    box-shadow: var(--elevation-2);
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    box-sizing: border-box;
    text-align: left;
  }

  .body:focus {
    outline: none;
  }

  .header {
    padding: 14px 24px;
    display: flex;
    justify-content: space-between;
    align-items: center;
    border-bottom: 1px solid var(--card-color);
  }

  h2 {
    margin: 0;
    font-size: var(--font-md);
    font-weight: var(--weight-light);
    color: var(--text-color-default);
  }

  .content {
    padding: 20px 24px 24px;
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .screenshot {
    position: relative;
    align-self: center;
    width: min(100%, calc((80vh - 16rem) * 9 / 5));
    width: min(100%, calc((80dvh - 16rem) * 9 / 5));
    aspect-ratio: 9 / 5;
    background: var(--background);
    border: 1px solid var(--card-color);
    border-radius: var(--radius-sm);
    overflow: hidden;
  }

  .screenshot img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    object-position: left top;
    display: block;
  }

  .highlight {
    position: absolute;
    box-sizing: border-box;
    border: 2px solid var(--color-primary-500);
    border-radius: var(--radius-sm);
    box-shadow: 0 0 0 4px color-mix(in oklab, var(--color-primary-400) 30%, transparent);
    pointer-events: none;
  }

  .highlight.circle {
    border-radius: var(--radius-full);
  }

  .text {
    display: grid;
  }

  .step-text {
    grid-area: 1 / 1;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .step-text.hidden {
    visibility: hidden;
  }

  h3 {
    margin: 0;
    font-size: var(--font-base);
    font-weight: var(--weight-bold);
    color: var(--text-color-default);
  }

  p {
    margin: 0;
    font-size: var(--font-sm);
    line-height: 1.55;
    color: var(--text-color-light);
  }

  .footer {
    padding: 12px 24px;
    border-top: 1px solid var(--card-color);
    display: grid;
    grid-template-columns: 1fr auto 1fr;
    column-gap: 12px;
    align-items: center;
  }

  .footer-start {
    display: flex;
    justify-content: flex-start;
  }

  .step-dots {
    display: flex;
    justify-content: center;
    gap: 8px;
  }

  .step-dot {
    width: 6px;
    height: 6px;
    border-radius: var(--radius-full);
    background: var(--foreground);
  }

  .step-dot.current {
    background: var(--button-primary);
  }

  .footer-end {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }

  .step-status {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
</style>

<script lang="ts">
  import { tick } from 'svelte'
  import Icon from '@iconify/svelte'
  import Modal from '../modal/Modal.svelte'
  import Button from '../button/Button.svelte'
  import IconButton from '../button/IconButton.svelte'
  import { routeUrl } from '../../../utils/path'
  import { createPatchRequest } from '../../../lib/create-request'
  import { apiUrl } from '../../../utils/api'
  import { activeTheme } from '../../../lib/theme'

  export let open = false
  export let onDismiss: () => void = () => {}

  let body: HTMLDivElement

  interface Highlight {
    shape: 'square' | 'circle'
    left: number
    top: number
    width: number
    height: number
  }

  interface Step {
    title: string
    body: string
    image: string
    alt: string
    highlight?: Highlight
  }

  const steps: Step[] = [
    {
      title: 'Have multiple documents open',
      body: "Documents you open are listed in the 'Open' section in the sidebar. Each document stays loaded as you left it.",
      image: 'open-documents',
      alt: 'The reader with the sidebar Open section listing three documents',
    },
    {
      title: 'Open a document pinned',
      body: 'Use the button on a cover to open the document pinned.',
      image: 'new-tab-button',
      alt: 'Library covers with the open-pinned button showing on the first cover',
      highlight: { shape: 'circle', left: 6.01, top: 29.5, width: 4.53, height: 8.16 },
    },
    {
      title: 'Pin the current document',
      body: 'Double-click the active open document to pin it.',
      image: 'keep-tab',
      alt: 'The sidebar Open section with the current document name in italics',
      highlight: { shape: 'square', left: 0.53, top: 35.26, width: 26.53, height: 10.79 },
    },
    {
      title: 'Pin every open document',
      body: "Enable 'Keep every document open' to pin open documents as a default.",
      image: 'new-tabs-setting',
      alt: 'The Settings dialog with the Keep every document open setting',
      highlight: { shape: 'square', left: 16.69, top: 70, width: 65.83, height: 13.12 },
    },
  ]

  let current = 0
  let footerEnd: HTMLDivElement

  $: step = steps[current]
  $: isLast = current === steps.length - 1

  const highlightStyle = ({ left, top, width, height }: Highlight) =>
    `left: ${left}%; top: ${top}%; width: ${width}%; height: ${height}%;`

  const handleNext = () => {
    if (isLast) {
      open = false
    } else {
      current += 1
    }
  }

  const handleBack = async () => {
    current = Math.max(current - 1, 0)

    if (current === 0) {
      await tick()
      footerEnd.querySelector('button')?.focus()
    }
  }

  const handleClose = () => {
    open = false
  }

  const markShown = async () => {
    try {
      const response = await fetch(
        ...createPatchRequest(apiUrl('api/settings'), JSON.stringify({ tabs_onboarding_shown: true }), {
          'Content-Type': 'application/json',
        }),
      )

      if (!response.ok) {
        console.error('Failed to save tabs onboarding state:', response.statusText)
      }
    } catch (e) {
      console.error('Failed to save tabs onboarding state:', e)
    }
  }

  let wasOpen = false

  $: if (open) {
    wasOpen = true
    tick().then(() => body?.focus())
  } else if (wasOpen) {
    wasOpen = false
    markShown()
    onDismiss()
  }
</script>

<Modal bind:open="{open}">
  <div class="body" bind:this="{body}" tabindex="-1">
    <div class="header">
      <h2>New in Inkheart 1.5: Open documents</h2>
      <IconButton onClick="{handleClose}" ariaLabel="Close">
        <Icon icon="mdi:close" width="18" />
      </IconButton>
    </div>

    <div class="content">
      <div class="screenshot">
        <img src="{routeUrl(`static/img/onboarding/${step.image}-${$activeTheme}.webp`)}" alt="{step.alt}" />
        {#if step.highlight}
          <span
            class="highlight"
            class:circle="{step.highlight.shape === 'circle'}"
            style="{highlightStyle(step.highlight)}"
            aria-hidden="true"
          ></span>
        {/if}
      </div>

      <div class="text">
        {#each steps as item, index}
          <div class="step-text" class:hidden="{index !== current}" aria-hidden="{index !== current}">
            <h3>{item.title}</h3>
            <p>{item.body}</p>
          </div>
        {/each}
      </div>
    </div>

    <div class="footer">
      <div class="footer-start">
        {#if !isLast}
          <Button variant="link" onClick="{handleClose}">Skip</Button>
        {/if}
      </div>

      <div class="step-dots" aria-hidden="true">
        {#each steps as _, index}
          <span class="step-dot" class:current="{index === current}"></span>
        {/each}
      </div>
      <p class="step-status" aria-live="polite">Step {current + 1} of {steps.length}: {step.title}</p>

      <div class="footer-end" bind:this="{footerEnd}">
        {#if current > 0}
          <Button variant="secondary" onClick="{handleBack}">Back</Button>
        {/if}
        <Button variant="primary" onClick="{handleNext}">{isLast ? 'Done' : 'Next'}</Button>
      </div>
    </div>
  </div>
</Modal>
