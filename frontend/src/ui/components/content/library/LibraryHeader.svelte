<style>
  @import '../../../../media-queries.css';
  .wrapper {
    position: sticky;
    top: 0;
  }

  .header {
    width: 100%;
    height: 5.5rem;

    display: grid;
    grid-template-columns: 1fr 3fr;
    grid-template-areas: 'title main';

    background: var(--background);
    box-shadow: var(--elevation-1);
  }

  .header-main {
    grid-area: main;

    display: flex;
    flex-direction: row;

    justify-content: left;
    align-items: center;

    margin-left: 10%;
    margin-right: 3rem;
  }

  .item-title {
    grid-area: title;
    display: flex;
    flex-direction: row;

    align-items: center;

    margin-left: 3rem;
    margin-right: 3rem;

    overflow: hidden;
  }

  .item-title h3 {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  h3:focus {
    border: none;
    outline: none;
  }

  .search {
    width: 100%;
    max-width: 40rem;
    margin-left: -5rem;

    display: flex;
  }

  .buttons {
    display: flex;
  }

  .view-options {
    margin-left: 1rem;
  }

  @media (--medium-viewport) {
    .item-title {
      display:none;
    }

    .header {
      grid-template-columns: 1fr;
      grid-template-areas: 'main';
    }

    .header-main {
      margin:0;
      justify-content: space-between;
    }

    .search {
      margin-left: 1rem;
    }

    .search:focus {
      width: 100%;
    }
  }

  @media (--small-viewport) {

    .hide-small {
      display:none;
    }
  }
</style>

<script lang="ts">
  import SearchBox from './search/SearchBox.svelte'
  import SortMenu from './sort/SortMenu.svelte'
  import ViewMenu from './view-options/ViewMenu.svelte'

  export let title = ''

  export let onSearchChange
  export let onSearch
  export let onClear

  export let sortableProps

  let searchFocused = false

  const onFocus = () => {
    searchFocused = true
  }

  const onBlur = () => {
    setTimeout(() => {
      searchFocused = false
    }, 100)
    
  }
</script>

<div class="wrapper">
  <div class="header">
    <div class="item-title">
      <h3 title="{title}">{title}</h3>
    </div>
    <div class="header-main">
      <div class="search">
        <SearchBox onInput="{onSearchChange}" onSearch="{onSearch}" onClear={onClear} onFocus={onFocus} onBlur={onBlur}></SearchBox>
      </div>
      <div class="buttons {searchFocused ? "hide-small" : ""}">
        <SortMenu sortableProps="{sortableProps}"></SortMenu>
        <div class="view-options"><ViewMenu></ViewMenu></div>
      </div>
      
    </div>
  </div>
  <slot />
</div>
