<script lang="ts">
  import { api } from "../api";
  import type { OnlineResult } from "../types";

  let { items, disabled = false, onChoose }: {
    items: OnlineResult[];
    disabled?: boolean;
    onChoose: (result: OnlineResult) => void;
  } = $props();

  const previews = new Map<string, Promise<string>>();
  function preview(item: OnlineResult) {
    const url = item.thumbnail_url ?? item.image_url;
    let task = previews.get(url);
    if (!task) {
      if (previews.size >= 64) previews.clear();
      task = api.onlineThumbnail(url).catch(() => "");
      previews.set(url, task);
    }
    return task;
  }
</script>

{#if items.length}
  <div class="online-choices" aria-label="Pittogrammi online">
    {#each items as item (`${item.provider}:${item.id}`)}
      <button class="btn" type="button" {disabled} onclick={() => onChoose(item)} title={item.license}>
        {#await preview(item) then image}
          {#if image}<img src={image} alt="" />{/if}
        {/await}
        <strong>{item.title}</strong>
        <small>{item.source}</small>
      </button>
    {/each}
  </div>
{/if}

<style>
  .online-choices {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 92px), 1fr));
    gap: .4rem;
  }
  button { display: grid; justify-items: center; gap: .2rem; min-height: 44px; overflow-wrap: anywhere; }
  img { width: 52px; height: 52px; object-fit: contain; }
</style>
