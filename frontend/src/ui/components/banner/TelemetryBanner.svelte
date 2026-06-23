<style>
  .banner {
    position: fixed;
    bottom: 1.5rem;
    left: 50%;
    transform: translateX(-50%);
    max-width: 60rem;
    width: calc(100% - 3rem);
    background: var(--background);
    border: 2px solid var(--card-color);
    border-radius: var(--radius-md);
    padding: 1rem 1.25rem;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1.5rem;
    z-index: 300;
    box-shadow: 0 4px 20px rgba(0, 0, 0, 0.15);
  }

  .message {
    flex: 1;
    color: var(--text-color-light);
    font-size: var(--font-sm);
    line-height: 1.4;
    text-align: left;
  }

  .message p {
    margin: 0 0 0.35rem 0;
  }

  .message p:last-child {
    margin-bottom: 0;
  }

  .actions {
    display: flex;
    gap: 0.75rem;
    align-items: center;
    flex-shrink: 0;
  }

  button {
    padding: 0.5rem 1rem;
    border-radius: var(--radius-sm);
    font-size: var(--font-sm);
    cursor: pointer;
    border: none;
    transition: all 0.2s;
    white-space: nowrap;
  }

  .learn-more {
    background: transparent;
    color: var(--button-primary);
    text-decoration: underline;
    padding: 0.5rem 0.75rem;
  }

  .learn-more:hover {
    color: var(--text-color-default);
  }

  .disable {
    background: var(--card-color);
    color: var(--text-color-default);
    border: 1px solid var(--separator-1);
  }

  .disable:hover {
    background: var(--separator-1);
  }

  .okay {
    background: var(--button-primary);
    color: white;
    font-weight: var(--weight-body);
  }

  .okay:hover {
    opacity: 0.9;
  }

  @media (max-width: 768px) {
    .banner {
      flex-direction: column;
      align-items: stretch;
      padding: 1rem;
      gap: 1rem;
    }

    .actions {
      flex-direction: column;
      width: 100%;
    }

    button {
      width: 100%;
    }
  }
</style>

<script lang="ts">
  import { createPatchRequest } from '../../../lib/create-request'
  import { apiUrl } from '../../../utils/api'
  import { createEventDispatcher } from 'svelte'
  import TelemetryInfoModal from './TelemetryInfoModal.svelte'

  const dispatch = createEventDispatcher()

  let showInfoModal = false

  const handleLearnMore = () => {
    showInfoModal = true
  }

  const handleDisable = async () => {
    await updateTelemetrySetting(false)
    dispatch('close')
  }

  const handleOkay = async () => {
    await updateTelemetrySetting(true)
    dispatch('close')
  }

  const updateTelemetrySetting = async (enabled: boolean) => {
    try {
      const response = await fetch(
        ...createPatchRequest(
          apiUrl('api/settings'),
          JSON.stringify({ telemetry_enabled: enabled, telemetry_banner_shown: true }),
          { 'Content-Type': 'application/json' },
        ),
      )
      if (!response.ok) {
        console.error('Failed to update telemetry setting:', response.statusText)
      }
    } catch (e) {
      console.error('Failed to update telemetry setting:', e)
    }
  }
</script>

<div class="banner">
  <div class="message">
    <p>
      Inkheart collects anonymous instance telemetry to help with development. Data collected includes: server activity,
      version, rough library size, country-level location, and CPU architecture. User data, files, and navigation are
      not tracked.
    </p>
    <p>Telemetry can be toggled on or off in the Settings.</p>
  </div>
  <div class="actions">
    <button class="learn-more" on:click="{handleLearnMore}">Learn More</button>
    <button class="disable" on:click="{handleDisable}">Disable</button>
    <button class="okay" on:click="{handleOkay}">Okay</button>
  </div>
</div>

<TelemetryInfoModal bind:open="{showInfoModal}" />
