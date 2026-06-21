<style>
  .settings-container {
    position: absolute;
    bottom: 1rem;
    right: 1rem;
    transition: all 0.2s;
  }

  .settings-container.compact {
    right: 50%;
    transform: translateX(50%);
  }

  .settings-icon {
    all: unset;
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
    color: var(--text-color-light);
    font-size: var(--font-2xl);
  }
</style>

<script lang="ts">
  import Icon from '@iconify/svelte'
  import SettingsModal from './SettingsModal.svelte'

  export let compact = false

  let settingsOpen = false

  const handleClick = () => {
    settingsOpen = true
  }
</script>

<div class="settings-container" class:compact="{compact}">
  <button class="settings-icon" on:click="{handleClick}" aria-label="Settings">
    <Icon icon="mdi:cog" />
  </button>
</div>

<SettingsModal bind:open="{settingsOpen}" />
