<style>
  .icon-button {
    all: unset;
    cursor: pointer;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    
    width: 2.5rem;
    height: 2.5rem;
    border-radius: var(--radius-sm);
    
    color: var(--text-color-light);
    background-color: transparent;
    
    transition: all 0.2s;
  }

  .icon-button:hover {
    background-color: var(--card-subtle);
    color: var(--text-color-default);
  }

  .icon-button:active {
    background-color: var(--card-color);
  }

  .icon-button.primary {
    color: var(--button-primary);
  }

  .icon-button.primary:hover {
    background-color: var(--card-subtle);
    box-shadow: 0 0 0.3rem var(--button-primary);
  }
</style>

<script lang="ts">
  export let handleClick = () => {}
  export let primary = false
  export let ariaLabel = 'Button'
</script>

<button
  class="icon-button"
  class:primary="{primary}"
  on:click="{handleClick}"
  aria-label="{ariaLabel}"
>
  <slot />
</button>
