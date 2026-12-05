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
      <button
        class="online-choice"
        type="button"
        {disabled}
        onclick={() => onChoose(item)}
        title={`${item.title} — ${item.source}${item.license ? ` (${item.license})` : ""}`}
      >
        {#await preview(item) then image}
          {#if image}
            <img class="online-choice__media" src={image} alt="" loading="lazy" />
          {:else}
            <span class="online-choice__empty" aria-hidden="true">?</span>
          {/if}
        {/await}
        <strong class="online-choice__title">{item.title}</strong>
        <small class="online-choice__source">{item.source}</small>
      </button>
    {/each}
  </div>
{/if}

<style>
  .online-choices {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 104px), 1fr));
    align-items: stretch;
    gap: 6px;
    min-width: 0;
  }

  .online-choice {
    display: grid;
    grid-template-rows: auto auto auto;
    justify-items: center;
    align-content: start;
    gap: 2px;
    min-width: 0;
    max-width: 100%;
    min-height: 86px;
    padding: 6px;
    border: 1px solid var(--border, #e2e8f0);
    border-radius: 10px;
    background: var(--surface, #fff);
    color: inherit;
    font: inherit;
    text-align: center;
    white-space: normal;
    overflow: hidden;
    cursor: pointer;
    touch-action: manipulation;
  }

  .online-choice:hover {
    background: var(--accent-soft, #f1f5f9);
    border-color: var(--accent, #2463eb);
  }

  .online-choice:disabled { opacity: 0.6; cursor: progress; }

  .online-choice__media {
    width: 44px;
    height: 44px;
    object-fit: contain;
    flex: none;
  }

  .online-choice__empty {
    display: grid;
    place-items: center;
    width: 44px;
    height: 44px;
    color: var(--muted, #64748b);
    font-weight: 700;
  }

  .online-choice__title {
    display: -webkit-box;
    -webkit-line-clamp: 2;
    -webkit-box-orient: vertical;
    max-width: 100%;
    overflow: hidden;
    overflow-wrap: anywhere;
    font-size: 0.72rem;
    font-weight: 600;
    line-height: 1.15;
  }

  .online-choice__source {
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 0.6rem;
    color: var(--muted, #64748b);
    line-height: 1.15;
  }
</style>
