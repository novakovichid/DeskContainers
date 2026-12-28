<script lang="ts">
  import type { CardView, ItemView, Settings } from "./types";
  import { openItem, revealItem } from "./api";

  let {
    card,
    settings,
    onEdit,
  }: {
    card: CardView;
    settings: Settings;
    onEdit: (card: CardView) => void;
  } = $props();

  let expanded = $state(false);

  const limit = $derived(expanded ? Number.MAX_SAFE_INTEGER : Math.max(1, card.maxVisible));
  const apps = $derived(card.items.filter((i) => i.kind === "shortcut"));
  const files = $derived(card.items.filter((i) => i.kind !== "shortcut"));

  const layout = $derived.by(() => {
    if (card.viewMode === "tile") {
      const shown = card.items.slice(0, limit);
      return {
        tiles: shown,
        apps: [] as ItemView[],
        files: [] as ItemView[],
        hidden: card.items.length - shown.length,
      };
    }
    if (card.viewMode === "list") {
      const shown = card.items.slice(0, limit);
      return {
        tiles: [] as ItemView[],
        apps: [] as ItemView[],
        files: shown,
        hidden: card.items.length - shown.length,
      };
    }
    const shownApps = apps.slice(0, limit);
    const shownFiles = files.slice(0, limit);
    return {
      tiles: [] as ItemView[],
      apps: shownApps,
      files: shownFiles,
      hidden: apps.length - shownApps.length + (files.length - shownFiles.length),
    };
  });

  const captionUnder = $derived(settings.caption === "under");
  const captionInside = $derived(settings.caption === "inside");

  function badge(item: ItemView): string {
    if (item.kind === "folder") return "DIR";
    const e = (item.ext || "").toUpperCase();
    return e ? e.slice(0, 3) : "?";
  }

  function onContext(e: MouseEvent, path: string): void {
    e.preventDefault();
    revealItem(path);
  }
</script>

{#snippet tile(item: ItemView)}
  <button
    class="tile {item.kind === 'shortcut' ? 'app-only' : ''}"
    ondblclick={() => openItem(item.path)}
    oncontextmenu={(e) => onContext(e, item.path)}
    title={item.name}
  >
    {#if item.icon}
      <img class="ticon" src={item.icon} alt="" draggable="false" />
    {:else}
      <span class="fallback">{badge(item)}</span>
    {/if}
    {#if item.kind !== "shortcut"}
      <span class="tname">{item.name}</span>
    {/if}
  </button>
{/snippet}

{#snippet row(item: ItemView)}
  <button
    class="frow"
    ondblclick={() => openItem(item.path)}
    oncontextmenu={(e) => onContext(e, item.path)}
    title={item.name}
  >
    {#if item.icon}
      <img class="ficon" src={item.icon} alt="" draggable="false" />
    {:else}
      <span class="fbadge">{badge(item)}</span>
    {/if}
    <span class="fname">{item.name}</span>
  </button>
{/snippet}

<div class="slot">
  <div class="card size-{card.iconSize} {card.kind === 'inbox' ? 'inbox' : ''}">
    {#if card.kind === "category"}
      <button class="dots" onclick={() => onEdit(card)} title="Настроить карточку" aria-label="Настроить карточку">⋯</button>
    {/if}

    {#if captionInside}
      <div class="cap-inside">
        {card.title}
        {#if card.kind === "inbox"}<span class="chip-amber">{card.total}</span>{/if}
      </div>
    {/if}

    {#if layout.tiles.length > 0}
      <div class="tiles">
        {#each layout.tiles as item (item.path)}
          {@render tile(item)}
        {/each}
      </div>
    {/if}

    {#if layout.apps.length > 0}
      <div class="apps">
        {#each layout.apps as item (item.path)}
          {@render tile(item)}
        {/each}
      </div>
    {/if}

    {#if layout.files.length > 0}
      <div class="files">
        {#each layout.files as item (item.path)}
          {@render row(item)}
        {/each}
      </div>
    {/if}

    {#if card.items.length === 0}
      <div class="empty">пока пусто</div>
    {/if}

    {#if layout.hidden > 0}
      <button class="more" onclick={() => (expanded = true)}>ещё {layout.hidden}</button>
    {:else if expanded && card.items.length > 0}
      <button class="more" onclick={() => (expanded = false)}>свернуть</button>
    {/if}
  </div>

  {#if captionUnder}
    <div class="cap">
      {card.title}
      {#if card.kind === "inbox"}
        <span class="chip-amber">{card.total}</span>
      {/if}
    </div>
  {/if}
</div>

<style>
  .slot {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .card {
    position: relative;
    flex: 1;
    border-radius: 26px;
    padding: 22px 24px;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    background: linear-gradient(160deg, rgba(46, 52, 66, 0.56), rgba(20, 23, 31, 0.5));
    border: 1px solid rgba(255, 255, 255, 0.085);
    box-shadow:
      0 26px 50px -30px rgba(0, 0, 0, 0.85),
      inset 0 1px 0 rgba(255, 255, 255, 0.08);
    -webkit-backdrop-filter: blur(24px) saturate(140%);
    backdrop-filter: blur(24px) saturate(140%);
    --tile: 52px;
  }

  .card.size-s {
    --tile: 42px;
  }
  .card.size-m {
    --tile: 52px;
  }
  .card.size-l {
    --tile: 64px;
  }

  .card.inbox {
    border: 1px dashed rgba(255, 190, 90, 0.34);
    background: linear-gradient(160deg, rgba(64, 50, 30, 0.44), rgba(24, 21, 16, 0.42));
  }

  .dots {
    position: absolute;
    top: 11px;
    right: 12px;
    width: 26px;
    height: 26px;
    border-radius: 8px;
    border: none;
    display: grid;
    place-items: center;
    background: rgba(255, 255, 255, 0.07);
    color: rgba(255, 255, 255, 0.55);
    font-size: 15px;
    line-height: 1;
    cursor: pointer;
    opacity: 0;
    transition: opacity 0.15s;
    z-index: 2;
  }
  .card:hover .dots,
  .dots:focus-visible {
    opacity: 1;
  }
  .dots:hover {
    background: rgba(110, 160, 255, 0.22);
    color: #cfe2ff;
  }

  .cap {
    margin-top: 10px;
    display: flex;
    justify-content: center;
    align-items: center;
    gap: 8px;
    font-size: 16px;
    font-weight: 500;
    color: rgba(240, 244, 250, 0.93);
    text-shadow: 0 1px 6px rgba(0, 0, 0, 0.35);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .cap-inside {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 14px;
    font-weight: 600;
    color: rgba(240, 244, 250, 0.95);
    padding-bottom: 10px;
    margin-bottom: 4px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.07);
  }

  .chip-amber {
    font-size: 9.5px;
    font-weight: 700;
    letter-spacing: 0.1em;
    padding: 3px 8px;
    border-radius: 999px;
    background: rgba(255, 176, 64, 0.14);
    color: #ffc46b;
    border: 1px solid rgba(255, 176, 64, 0.28);
  }

  .apps {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    align-content: center;
    justify-items: center;
    row-gap: 26px;
    flex: 1;
  }

  .tiles {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    justify-items: center;
    row-gap: 20px;
    column-gap: 8px;
    flex: 1;
    align-content: center;
  }

  .tile {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    background: none;
    border: none;
    padding: 4px 2px;
    color: inherit;
    font: inherit;
    cursor: default;
    max-width: 100%;
    border-radius: 14px;
  }
  .tile:hover {
    background: rgba(255, 255, 255, 0.05);
  }

  .ticon {
    width: var(--tile);
    height: var(--tile);
    object-fit: contain;
    filter: drop-shadow(0 6px 10px rgba(0, 0, 0, 0.35));
  }
  .apps .tile .ticon {
    width: calc(var(--tile) + 4px);
    height: calc(var(--tile) + 4px);
  }

  .tname {
    font-size: 11.5px;
    line-height: 1.25;
    color: rgba(238, 242, 248, 0.86);
    text-align: center;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
    word-break: break-word;
    max-width: 100%;
  }

  .fallback {
    width: var(--tile);
    height: var(--tile);
    border-radius: 14px;
    display: grid;
    place-items: center;
    font-size: 11px;
    font-weight: 700;
    color: #fff;
    background: linear-gradient(150deg, #6b7a95, #3d4860);
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.22);
  }

  .files {
    display: flex;
    flex-direction: column;
    gap: 5px;
    flex: 1;
    justify-content: center;
  }

  .frow {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 4px 8px;
    border-radius: 11px;
    min-width: 0;
    background: none;
    border: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: default;
    width: 100%;
  }
  .frow:hover {
    background: rgba(255, 255, 255, 0.055);
  }

  .ficon {
    flex: none;
    width: 28px;
    height: 28px;
    object-fit: contain;
  }
  .fbadge {
    flex: none;
    width: 28px;
    height: 28px;
    border-radius: 8px;
    display: grid;
    place-items: center;
    color: #fff;
    font-size: 9px;
    font-weight: 700;
    background: linear-gradient(150deg, #6b7a95, #3d4860);
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.22);
  }

  .fname {
    flex: 1;
    min-width: 0;
    font-size: 13px;
    color: rgba(238, 242, 248, 0.93);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .empty {
    flex: 1;
    display: grid;
    place-items: center;
    font-size: 12.5px;
    color: rgba(235, 240, 248, 0.35);
    min-height: 80px;
  }

  .more {
    margin-top: 8px;
    padding: 4px 10px;
    border: none;
    border-radius: 9px;
    background: none;
    font: inherit;
    font-size: 11.5px;
    color: rgba(235, 240, 248, 0.5);
    cursor: pointer;
    align-self: center;
  }
  .more:hover {
    color: rgba(235, 240, 248, 0.8);
    background: rgba(255, 255, 255, 0.05);
  }
</style>
