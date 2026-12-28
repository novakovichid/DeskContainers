<script lang="ts">
  import type { CardView, ItemView, Settings } from "./types";
  import { openItem, revealItem } from "./api";

  let {
    card,
    settings,
    newPaths,
    onEdit,
    onReassign,
    onPortalDrop,
    onToggleCollapse,
  }: {
    card: CardView;
    settings: Settings;
    newPaths: Set<string>;
    onEdit: (card: CardView) => void;
    onReassign: (path: string, cardId: string) => void;
    onPortalDrop: (path: string, cardId: string) => void;
    onToggleCollapse: (card: CardView, collapsed: boolean) => void;
  } = $props();

  let expanded = $state(false);
  let dragOver = $state(false);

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
  const isPortal = $derived(card.kind === "portal");
  const isInbox = $derived(card.kind === "inbox");

  function badge(item: ItemView): string {
    if (item.kind === "folder") return "DIR";
    const e = (item.ext || "").toUpperCase();
    return e ? e.slice(0, 3) : "?";
  }

  function onContext(e: MouseEvent, path: string): void {
    e.preventDefault();
    revealItem(path);
  }

  function onItemDragStart(e: DragEvent, path: string): void {
    if (!e.dataTransfer) return;
    e.dataTransfer.setData("application/x-dc-path", path);
    e.dataTransfer.setData("text/plain", path);
    e.dataTransfer.effectAllowed = "move";
  }

  function hasOurPath(e: DragEvent): boolean {
    return !!e.dataTransfer && Array.from(e.dataTransfer.types).includes("application/x-dc-path");
  }

  function onDragOver(e: DragEvent): void {
    if (!hasOurPath(e)) return;
    e.preventDefault();
    if (e.dataTransfer) e.dataTransfer.dropEffect = "move";
    dragOver = true;
  }

  function onDragLeave(): void {
    dragOver = false;
  }

  function onDrop(e: DragEvent): void {
    e.preventDefault();
    dragOver = false;
    const path = e.dataTransfer?.getData("application/x-dc-path");
    if (!path) return;
    if (isPortal) onPortalDrop(path, card.id);
    else onReassign(path, card.id);
  }
</script>

{#snippet tile(item: ItemView)}
  <button
    class="tile {item.kind === 'shortcut' ? 'app-only' : ''} {newPaths.has(item.path) ? 'fresh' : ''}"
    draggable="true"
    ondragstart={(e) => onItemDragStart(e, item.path)}
    ondblclick={() => openItem(item.path)}
    oncontextmenu={(e) => onContext(e, item.path)}
    title={item.name}
  >
    {#if item.agentPending}<span class="think-dot" title="Агент думает…">…</span>{/if}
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
    class="frow {newPaths.has(item.path) ? 'fresh' : ''}"
    draggable="true"
    ondragstart={(e) => onItemDragStart(e, item.path)}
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
    {#if item.agentPending}
      <span class="think">агент думает…</span>
    {/if}
  </button>
{/snippet}

<div class="slot" data-card-id={card.id}>
  {#if card.collapsed}
    <button
      class="pill {isPortal ? 'portal' : ''} {dragOver ? 'drag-over' : ''}"
      onclick={() => onToggleCollapse(card, false)}
      ondragover={onDragOver}
      ondragleave={onDragLeave}
      ondrop={onDrop}
      title={isPortal && card.path ? card.path : card.title}
    >
      <span class="glyph">
        {#if isPortal}
          <svg width="12" height="12" viewBox="0 0 24 24" fill="none"><path d="M3 6.5A2.5 2.5 0 0 1 5.5 4h4l2 2.5h7A2.5 2.5 0 0 1 21 9v8.5a2.5 2.5 0 0 1-2.5 2.5h-13A2.5 2.5 0 0 1 3 17.5v-11Z" fill="currentColor"/></svg>
        {:else}
          ▤
        {/if}
      </span>
      <span class="ptitle">{card.title}</span>
      <span class="cnt">{card.total}</span>
    </button>
  {:else}
    <div class="pwrap {isPortal ? 'portal' : ''}">
      {#if isPortal}
        <div class="tab">
          <svg width="13" height="13" viewBox="0 0 24 24" fill="none"><path d="M3 6.5A2.5 2.5 0 0 1 5.5 4h4l2 2.5h7A2.5 2.5 0 0 1 21 9v8.5a2.5 2.5 0 0 1-2.5 2.5h-13A2.5 2.5 0 0 1 3 17.5v-11Z" fill="currentColor"/></svg>
          портал
        </div>
      {/if}
      <div
        class="card size-{card.iconSize} {isInbox ? 'inbox' : ''} {isPortal ? 'portal' : ''} {dragOver ? 'drag-over' : ''}"
        ondragover={onDragOver}
        ondragleave={onDragLeave}
        ondrop={onDrop}
      >
        {#if !isInbox}
          <button class="dots" onclick={() => onEdit(card)} title="Настроить карточку" aria-label="Настроить карточку">⋯</button>
          <button class="dots fold" onclick={() => onToggleCollapse(card, true)} title="Свернуть карточку" aria-label="Свернуть карточку">⌃</button>
        {/if}

        {#if captionInside}
          <div class="cap-inside">
            {card.title}
            {#if isInbox}<span class="chip-amber">{card.total}</span>{/if}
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
          <div class="empty">{isPortal ? "папка пуста" : "пока пусто"}</div>
        {/if}

        {#if layout.hidden > 0}
          <button class="more" onclick={() => (expanded = true)}>ещё {layout.hidden}</button>
        {:else if expanded && card.items.length > 0}
          <button class="more" onclick={() => (expanded = false)}>свернуть</button>
        {/if}
      </div>
    </div>
  {/if}

  {#if captionUnder && !card.collapsed}
    <div class="cap" ondblclick={() => onToggleCollapse(card, true)} title="Двойной клик — свернуть">
      {card.title}
      {#if isInbox}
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

  .pwrap {
    position: relative;
    display: flex;
    flex-direction: column;
    flex: 1;
  }
  .pwrap.portal {
    padding-top: 24px;
  }

  .tab {
    position: absolute;
    top: 0;
    left: 18px;
    height: 32px;
    padding: 0 14px 0 10px;
    display: flex;
    align-items: center;
    gap: 6px;
    color: #ffd591;
    font-size: 9.5px;
    font-weight: 700;
    letter-spacing: 0.11em;
    text-transform: uppercase;
    background: linear-gradient(180deg, rgba(240, 180, 74, 0.32), rgba(240, 180, 74, 0.18));
    border: 1px solid rgba(240, 180, 74, 0.36);
    border-bottom: none;
    border-radius: 12px 12px 0 0;
    -webkit-backdrop-filter: blur(18px);
    backdrop-filter: blur(18px);
    z-index: 0;
  }
  .tab svg {
    display: block;
  }

  .card {
    animation: cardIn calc(240ms * var(--motion, 1)) cubic-bezier(0.2, 0.8, 0.2, 1) both;
    position: relative;
    z-index: 1;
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
    transition: border-color 0.15s, box-shadow 0.15s;
  }

  @keyframes cardIn {
    from {
      opacity: 0;
      transform: translateY(8px) scale(0.985);
    }
    to {
      opacity: 1;
      transform: none;
    }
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

  .card.portal {
    background: linear-gradient(160deg, rgba(60, 52, 40, 0.56), rgba(24, 21, 18, 0.5));
    border-color: rgba(240, 180, 74, 0.3);
  }

  .card:hover {
    transform: translateY(-1px);
  }
  .card,
  .pill {
    transition: border-color calc(150ms * var(--motion, 1)), box-shadow calc(150ms * var(--motion, 1)), transform calc(150ms * var(--motion, 1));
  }
  .card.drag-over {
    border-color: rgba(140, 190, 255, 0.75);
    box-shadow:
      0 0 0 3px rgba(110, 160, 255, 0.22),
      0 26px 50px -30px rgba(0, 0, 0, 0.85),
      inset 0 1px 0 rgba(255, 255, 255, 0.08);
  }

  /* collapsed pill */
  .pill {
    animation: cardIn calc(220ms * var(--motion, 1)) cubic-bezier(0.2, 0.8, 0.2, 1) both;
    display: inline-flex;
    align-items: center;
    gap: 8px;
    height: 40px;
    padding: 0 14px 0 12px;
    border-radius: 999px;
    align-self: flex-start;
    max-width: 100%;
    cursor: pointer;
    color: inherit;
    font: inherit;
    background: linear-gradient(160deg, rgba(46, 52, 66, 0.62), rgba(20, 23, 31, 0.56));
    border: 1px solid rgba(255, 255, 255, 0.09);
    box-shadow:
      0 22px 44px -26px rgba(0, 0, 0, 0.85),
      inset 0 1px 0 rgba(255, 255, 255, 0.08);
    -webkit-backdrop-filter: blur(24px) saturate(140%);
    backdrop-filter: blur(24px) saturate(140%);
    transition: border-color 0.15s;
  }
  .pill:hover {
    border-color: rgba(130, 180, 255, 0.5);
    transform: translateY(-1px);
  }
  .pill.portal {
    background: linear-gradient(160deg, rgba(60, 52, 40, 0.62), rgba(24, 21, 18, 0.56));
    border-color: rgba(240, 180, 74, 0.3);
  }
  .pill.drag-over {
    border-color: rgba(140, 190, 255, 0.75);
    box-shadow: 0 0 0 3px rgba(110, 160, 255, 0.22);
  }
  .pill .glyph {
    width: 22px;
    height: 22px;
    border-radius: 7px;
    display: grid;
    place-items: center;
    font-size: 11px;
    color: #a9d3ff;
    background: rgba(110, 160, 255, 0.16);
    flex: none;
  }
  .pill.portal .glyph {
    color: #ffd591;
    background: rgba(240, 180, 74, 0.18);
  }
  .pill .ptitle {
    font-size: 13px;
    font-weight: 500;
    color: rgba(240, 244, 250, 0.95);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .pill .cnt {
    font-size: 11px;
    font-weight: 600;
    color: #a4b0c6;
    background: rgba(255, 255, 255, 0.07);
    padding: 1px 8px;
    border-radius: 999px;
    flex: none;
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
  .dots.fold {
    right: 42px;
    font-size: 13px;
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
    position: relative;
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
  .tile.fresh {
    background: rgba(90, 160, 255, 0.14);
    box-shadow: inset 0 0 0 1px rgba(120, 180, 255, 0.34);
    animation: newPulse calc(1.1s * var(--motion, 1)) ease-out 2;
  }
  .think-dot {
    position: absolute;
    top: -2px;
    right: 2px;
    width: 18px;
    height: 18px;
    border-radius: 50%;
    display: grid;
    place-items: center;
    background: rgba(22, 26, 36, 0.85);
    border: 1px solid rgba(120, 180, 255, 0.4);
    color: #a9d3ff;
    font-size: 11px;
    line-height: 1;
    animation: thinkBlink calc(1.2s * var(--motion, 1)) ease-in-out infinite;
  }
  .think {
    flex: none;
    font-size: 10px;
    color: #a9d3ff;
    opacity: 0.85;
    white-space: nowrap;
    animation: thinkBlink calc(1.2s * var(--motion, 1)) ease-in-out infinite;
  }
  @keyframes thinkBlink {
    50% {
      opacity: 0.35;
    }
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
  .frow.fresh {
    background: rgba(90, 160, 255, 0.14);
    box-shadow: inset 0 0 0 1px rgba(120, 180, 255, 0.34);
    animation: newPulse calc(1.1s * var(--motion, 1)) ease-out 2;
  }
  @keyframes newPulse {
    0% {
      box-shadow: inset 0 0 0 1px rgba(120, 180, 255, 0.4), 0 0 0 0 rgba(120, 180, 255, 0.45);
    }
    100% {
      box-shadow: inset 0 0 0 1px rgba(120, 180, 255, 0.34), 0 0 0 12px rgba(120, 180, 255, 0);
    }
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
