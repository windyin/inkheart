<style>
  .pin-container {
    position: relative;
  }

  .container {
    width: 15rem;
    height: 12rem;
    overflow: hidden;

    display: flex;
    justify-content: center;
  }

  .container.small {
    width: 10rem;
    height: 8rem;
  }

  .details.small {
    width: calc(10rem - 1rem);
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
      height: 7rem;
    }

    .details {
      width: calc(9rem - 1rem);
      font-size: var(--font-xs);
    }

    .container.small {
      width: 7rem;
      height: 5rem;
    }

    .details.small {
      width: calc(7rem - 1rem);
      font-size: var(--font-2xs);
    }
  }
</style>

<script lang="ts">
  import Folder from '../../icons/Folder.svelte'
  import Card from './Card.svelte'
  import PinButton from './PinButton.svelte'

  export let title = ''
  export let small = false
  export let itemId = ''
</script>

<Card padding="{false}">
  <div class="pin-container">
    {#if itemId}
      <PinButton itemId="{itemId}" itemName="{title}" />
    {/if}
    <div class="container {small ? 'small' : ''}">
      <Folder primaryColor="var(--card-contrast)" width="60%" height="auto" />
    </div>
    {#if title}
      <div class="details {small ? 'small' : ''}"><span class="title">{title}</span></div>
    {/if}
  </div>
</Card>
