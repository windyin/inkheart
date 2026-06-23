<style>
  .body {
    width: 50rem;
    max-width: 90vw;
    height: 35rem;
    max-height: 80vh;
    background: var(--background);
    border: 2px solid var(--card-color);
    display: flex;
    flex-direction: column;

    box-sizing: border-box;
  }

  .header {
    padding: 1.5rem 2rem;
    border-bottom: 2px solid var(--card-color);
    display: flex;
    justify-content: space-between;
  }

  h2 {
    margin: 0;
    font-size: var(--font-lg);
    font-weight: var(--weight-body);
    color: var(--text-color-default);
  }

  .close-button {
    all: unset;
    cursor: pointer;
    color: var(--text-color-light);
    font-size: var(--font-2xl);
  }

  .close-button:hover {
    color: var(--text-color-default);
  }

  .content {
    padding: 2rem;
    overflow-y: auto;
    flex: 1;
    text-align: left;
  }

  .footer {
    padding: 0 2rem 1.5rem 2rem;
    display: flex;
    justify-content: flex-end;
  }

  h3 {
    margin: 0 0 1.25rem 0;
    font-size: var(--font-base);
    font-weight: var(--weight-body);
    color: var(--text-color-default);
  }

  .section-header {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    margin-bottom: 1.25rem;
  }

  .section-header h3 {
    margin: 0;
  }

  .browser-only {
    font-size: var(--font-xs);
    color: var(--text-color-light);
    font-weight: var(--weight-light);
  }

  .section {
    margin-bottom: 2rem;
  }

  select {
    padding: 0.4rem 0.6rem;
    border: 2px solid var(--separator-1);
    background: var(--card-color);
    color: var(--text-color-default);
    border-radius: var(--radius-sm);
    font-size: var(--font-sm);
    cursor: pointer;
    margin-top: 0.5rem;
  }

  select:hover {
    border-color: var(--text-color-light);
  }

  select:focus {
    outline: none;
    border-color: var(--button-primary);
  }

  .setting-item {
    display: flex;
    gap: 0.75rem;
    align-items: flex-start;
    padding-left: 0.2rem;
  }

  input[type='checkbox'] {
    width: 1.1rem;
    height: 1.1rem;
    margin-top: 0.15rem;
    cursor: pointer;
    accent-color: var(--button-primary);
    flex-shrink: 0;
    appearance: none;
    border: 2px solid var(--separator-1);
    background: var(--card-color);
  }

  input[type='checkbox']:checked {
    background: var(--button-primary);
    border-color: var(--button-primary);
  }

  input[type='checkbox']:checked::after {
    content: '✓';
    display: block;
    color: white;
    font-size: var(--font-sm);
    text-align: center;
    line-height: 1.1rem;
  }

  input[type='checkbox']:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  label {
    flex: 1;
    color: var(--text-color-default);
    font-size: var(--font-sm);
  }

  input[type='checkbox']:disabled ~ div label {
    color: var(--text-color-light);
  }

  .description {
    margin-top: 0.4rem;
    font-size: var(--font-xs);
    line-height: 1.5;
    color: var(--text-color-light);
  }

  .loader {
    display: flex;
    justify-content: center;
    align-items: center;
    padding: 3rem 0;
  }

  .learn-more {
    background: transparent;
    color: var(--button-primary);
    text-decoration: underline;
    padding: 0.5rem 0;
    border: none;
    cursor: pointer;
    font-size: var(--font-xs);
  }

  .learn-more:hover {
    color: var(--text-color-default);
  }

  @media (max-width: 768px) {
    .body {
      width: 95vw;
      max-width: 90vw;
      height: auto;
      max-height: 85vh;
    }

    .header,
    .content {
      padding: 1.5rem;
    }
  }
</style>

<script lang="ts">
  import Modal from '../modal/Modal.svelte'
  import { SyncLoader } from 'svelte-loading-spinners'
  import { createGetRequest, createPatchRequest } from '../../../lib/create-request'
  import { apiUrl } from '../../../utils/api'
  import TelemetryInfoModal from '../banner/TelemetryInfoModal.svelte'
  import { progressTrackingStore, pageSpreadModeStore, defaultZoomStore } from '../../../stores/reader'

  export let open = false

  interface UserSettingsResponse {
    telemetry_enabled: boolean
    telemetry_banner_shown: boolean
    telemetry_config_override: boolean
  }

  let telemetryEnabled = false
  let telemetryConfigOverride = false
  let loading = true
  let initialized = false
  let previousTelemetryValue: boolean | null = null
  let showTelemetryInfo = false

  const handleClose = () => {
    open = false
  }

  const fetchSettings = async () => {
    try {
      loading = true
      const response = await fetch(...createGetRequest(apiUrl('api/settings')))
      if (response.ok) {
        const data: UserSettingsResponse = await response.json()
        telemetryEnabled = data.telemetry_enabled
        telemetryConfigOverride = data.telemetry_config_override
        previousTelemetryValue = data.telemetry_enabled
        initialized = true
      } else {
        console.error('Failed to fetch settings:', response.statusText)
      }
    } catch (e) {
      console.error('Failed to fetch settings:', e)
    } finally {
      loading = false
    }
  }

  const updateTelemetrySetting = async () => {
    try {
      const response = await fetch(
        ...createPatchRequest(apiUrl('api/settings'), JSON.stringify({ telemetry_enabled: telemetryEnabled }), {
          'Content-Type': 'application/json',
        }),
      )
      if (!response.ok) {
        console.error('Failed to update telemetry setting:', response.statusText)
      } else {
        previousTelemetryValue = telemetryEnabled
      }
    } catch (e) {
      console.error('Failed to update telemetry setting:', e)
    }
  }

  // Fetch settings when modal opens
  $: if (open && !initialized) {
    fetchSettings()
  }

  // Update settings when telemetry checkbox changes (only after user interaction)
  $: if (initialized && telemetryEnabled !== previousTelemetryValue) {
    updateTelemetrySetting()
  }
</script>

<Modal bind:open="{open}">
  <TelemetryInfoModal bind:open="{showTelemetryInfo}" />

  <div class="body">
    <div class="header">
      <h2>Settings</h2>
      <button class="close-button" on:click="{handleClose}" aria-label="Close">×</button>
    </div>

    <div class="content">
      <div class="section">
        <div class="section-header">
          <h3>Reader</h3>
          <span class="browser-only">(Browser only)</span>
        </div>

        <div class="setting-item">
          <input type="checkbox" bind:checked="{$progressTrackingStore}" id="progress-tracking" />
          <div>
            <label for="progress-tracking">Reading progress tracking</label>
            <div class="description">
              Remember your reading position in each document. Progress is saved locally in your browser.
            </div>
          </div>
        </div>

        <div class="setting-item" style="margin-top: 1rem;">
          <div style="flex: 1;">
            <label for="page-spread-mode">Default page spread mode</label>
            <div class="description" style="margin-bottom: 0.5rem;">
              Choose how pages are displayed in the reader by default.
            </div>
            <select id="page-spread-mode" bind:value="{$pageSpreadModeStore}">
              <option value="none">No spreads</option>
              <option value="odd">Odd spreads</option>
              <option value="even">Even spreads</option>
            </select>
          </div>
        </div>

        <div class="setting-item" style="margin-top: 1rem;">
          <div style="flex: 1;">
            <label for="default-zoom">Default zoom level</label>
            <div class="description" style="margin-bottom: 0.5rem;">
              Choose the zoom level the reader opens with by default.
            </div>
            <select id="default-zoom" bind:value="{$defaultZoomStore}">
              <option value="auto">Automatic</option>
              <option value="page-actual">Actual size</option>
              <option value="page-fit">Page fit</option>
              <option value="page-width">Page width</option>
              <option value="0.5">50%</option>
              <option value="0.75">75%</option>
              <option value="1">100%</option>
              <option value="1.25">125%</option>
              <option value="1.5">150%</option>
              <option value="2">200%</option>
              <option value="3">300%</option>
              <option value="4">400%</option>
            </select>
          </div>
        </div>
      </div>

      <div class="section">
        <h3>Privacy</h3>

        {#if loading}
          <div class="loader">
            <SyncLoader size="3" color="var(--button-primary)" unit="rem" duration="1s" />
          </div>
        {:else}
          <div class="setting-item">
            <input
              type="checkbox"
              bind:checked="{telemetryEnabled}"
              id="telemetry-setting"
              disabled="{telemetryConfigOverride || loading}"
            />
            <div>
              <label for="telemetry-setting">Enable Telemetry</label>
              <div class="description">
                Help improve Inkheart by sending anonymous instance telemetry (version, library size range,
                country-level location, and CPU architecture). This information helps guide development priorities and
                understand how Inkheart is used, without tracking individual users or documents.
                <br />
                <button type="button" class="learn-more" on:click="{() => (showTelemetryInfo = true)}"
                  >Learn more</button
                >
                {#if telemetryConfigOverride}
                  <br />
                  <strong>Note:</strong> Telemetry has been disabled in the application configuration.
                {/if}
              </div>
            </div>
          </div>
        {/if}
      </div>
    </div>
    <div class="footer">
      <a href="https://ko-fi.com/U7U06VWIR" target="_blank" rel="noreferrer">
        <img
          height="36"
          style="border:0px;height:36px;"
          src="https://storage.ko-fi.com/cdn/kofi6.png?v=6"
          alt="Buy Me a Coffee at ko-fi.com"
        />
      </a>
    </div>
  </div>
</Modal>
