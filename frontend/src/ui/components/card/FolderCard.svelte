<style>
  @import '../../../media-queries.css';
  .container {
    width: 15rem;
    height: 12rem;
    overflow: hidden;

    display: flex;
    justify-content: center;
  }

  .details {
    padding: 0.5rem;
    color: var(--text-color-light);
    font-size: 1.2rem;
    font-weight: 500;
    width: calc(15rem - 1rem);

    display: flex;
    flex-direction: row;
    justify-content: space-between;
  }

  .title {
    font-size: 1rem;
    font-weight: 500;
    padding-left: 0.3rem;

    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  @media (--small-viewport) {
    .container {
      max-width: 80vw;
    }
  }
</style>

<script lang="ts">
  import Folder from '../../icons/Folder.svelte'
  import Card from './Card.svelte'

  export let title = ''
</script>

<Card padding="{false}">
  <div class="container">
    <Folder primaryColor="var(--card-contrast)" width="60%" height="auto" />
  </div>
  {#if title}
    <div class="details"><span class="title">{title}</span></div>
  {/if}
</Card>
