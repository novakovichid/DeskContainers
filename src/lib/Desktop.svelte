<script lang="ts">
  import Card from "./Card.svelte";
  import type { CardView, Snapshot, ToastItem } from "./types";

  let {
    snapshot,
    toasts,
    newPaths,
    onNewCategory,
    onNewPortal,
    onEditCard,
    onReassign,
    onPortalDrop,
    onToggleCollapse,
    onCollapseAll,
    onSettings,
    onSearch,
    onToastClose,
  }: {
    snapshot: Snapshot;
    toasts: ToastItem[];
    newPaths: Set<string>;
    onNewCategory: () => void;
    onNewPortal: () => void;
    onEditCard: (card: CardView) => void;
    onReassign: (path: string, cardId: string) => void;
    onPortalDrop: (path: string, cardId: string) => void;
    onToggleCollapse: (card: CardView, collapsed: boolean) => void;
    onCollapseAll: () => void;
    onSettings: () => void;
    onSearch: () => void;
    onToastClose: (id: number) => void;
  } = $props();

  function onDesktopDblClick(e: MouseEvent): void {
    const t = e.target as HTMLElement | null;
    if (t && (t.classList.contains("desktop") || t.classList.contains("grid") || t.classList.contains("toplane"))) {
      onCollapseAll();
    }
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="desktop" style:--cols={snapshot.settings.columns} ondblclick={onDesktopDblClick}>
  <div class="toplane">
    {#each toasts as toast (toast.id)}
      <button class="toast" onclick={() => onToastClose(toast.id)} title="Скрыть">
        <span class="spark">✦</span>
        <span class="tcol">
          <span class="t1">{toast.title}</span>
          <span class="t2">{toast.sub}</span>
        </span>
      </button>
    {/each}
  </div>

  <div class="grid">
    {#each snapshot.cards as card (card.id)}
      <Card {card} settings={snapshot.settings} {newPaths} onEdit={onEditCard} {onReassign} {onPortalDrop} {onToggleCollapse} />
    {/each}

    <div class="slot">
      <button class="card add-card" onclick={onNewCategory}>
        <span class="plus">＋</span>
        <span class="add-text">
          Новая категория<br />
          <span>назови и опиши словами —</span><br />
          <span>остальное сделает сортировка</span>
        </span>
      </button>
      <div class="cap add-cap">＋ категория</div>
    </div>

    <div class="slot">
      <button class="card add-card" onclick={onNewPortal}>
        <span class="plus portal-plus">
          <svg width="20" height="20" viewBox="0 0 24 24" fill="none"><path d="M3 6.5A2.5 2.5 0 0 1 5.5 4h4l2 2.5h7A2.5 2.5 0 0 1 21 9v8.5a2.5 2.5 0 0 1-2.5 2.5h-13A2.5 2.5 0 0 1 3 17.5v-11Z" fill="currentColor"/></svg>
        </span>
        <span class="add-text">
          Портал в папку<br />
          <span>живое зеркало — «Загрузки»,</span><br />
          <span>«Документы», любая папка</span>
        </span>
      </button>
      <div class="cap add-cap">＋ портал</div>
    </div>
  </div>

  <div class="dock">
    <button class="dock-btn" onclick={onSearch} title="Поиск по столу">
      <span class="loupe">⌕</span> Поиск
    </button>
    <span class="sep"></span>
    <button class="dock-btn accent" onclick={onNewCategory}>＋ Категория</button>
    <span class="sep"></span>
    <button class="dock-btn" onclick={onSettings}>Настройки</button>
  </div>
</div>

<style>
  .desktop {
    position: fixed;
    inset: 0;
    padding: 14px 54px calc(58px + var(--taskbar, 0px));
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  .toplane {
    flex: none;
    height: 46px;
    margin-bottom: 8px;
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 8px;
    overflow: hidden;
  }

  .toast {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 5px 14px 5px 8px;
    border-radius: 14px;
    background: rgba(22, 26, 36, 0.74);
    border: 1px solid rgba(255, 255, 255, 0.1);
    box-shadow: 0 14px 30px -20px rgba(0, 0, 0, 0.8);
    -webkit-backdrop-filter: blur(20px);
    backdrop-filter: blur(20px);
    color: inherit;
    font: inherit;
    cursor: pointer;
    text-align: left;
    flex: none;
    animation: toastIn calc(240ms * var(--motion, 1)) cubic-bezier(0.2, 0.8, 0.2, 1) both;
  }
  @keyframes toastIn {
    from {
      opacity: 0;
      transform: translateX(28px) scale(0.96);
    }
    to {
      opacity: 1;
      transform: none;
    }
  }
  .spark {
    width: 26px;
    height: 26px;
    border-radius: 8px;
    display: grid;
    place-items: center;
    background: linear-gradient(150deg, rgba(110, 170, 255, 0.28), rgba(110, 170, 255, 0.1));
    color: #a9d3ff;
    font-size: 14px;
    flex: none;
  }
  .tcol {
    display: flex;
    flex-direction: column;
  }
  .t1 {
    font-size: 12px;
    color: #f0f4fa;
    font-weight: 500;
    white-space: nowrap;
  }
  .t2 {
    font-size: 10.5px;
    color: rgba(220, 228, 242, 0.55);
    margin-top: 1px;
    white-space: nowrap;
  }

  .grid {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: repeat(var(--cols, 3), minmax(0, 1fr));
    column-gap: 36px;
    row-gap: 16px;
    align-content: start;
    align-items: stretch;
    overflow: hidden;
  }

  .slot {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .card {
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
  }

  .add-card {
    flex: 1;
    align-items: center;
    justify-content: center;
    gap: 10px;
    border-style: dashed;
    border-color: rgba(255, 255, 255, 0.14);
    background: rgba(255, 255, 255, 0.02);
    min-height: 170px;
    color: inherit;
    font: inherit;
    cursor: pointer;
    transition: border-color 0.15s, background 0.15s;
  }
  .add-card:hover {
    border-color: rgba(130, 180, 255, 0.45);
    background: rgba(110, 160, 255, 0.06);
  }

  .plus {
    width: 44px;
    height: 44px;
    border-radius: 14px;
    display: grid;
    place-items: center;
    background: rgba(255, 255, 255, 0.06);
    color: rgba(255, 255, 255, 0.55);
    font-size: 22px;
    font-weight: 300;
  }
  .portal-plus {
    color: #ffd591;
    background: rgba(240, 180, 74, 0.14);
  }
  .add-text {
    font-size: 13px;
    color: rgba(235, 240, 248, 0.55);
    text-align: center;
    line-height: 1.45;
  }
  .add-text span {
    font-size: 11.5px;
    color: rgba(235, 240, 248, 0.38);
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
  }
  .add-cap {
    opacity: 0.55;
  }

  .dock {
    position: absolute;
    left: 50%;
    bottom: calc(12px + var(--taskbar, 0px));
    transform: translateX(-50%);
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 5px 8px;
    border-radius: 999px;
    background: rgba(16, 19, 27, 0.68);
    border: 1px solid rgba(255, 255, 255, 0.09);
    -webkit-backdrop-filter: blur(20px);
    backdrop-filter: blur(20px);
    box-shadow: 0 14px 30px -18px rgba(0, 0, 0, 0.8);
    white-space: nowrap;
  }
  .dock-btn {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 6px 13px;
    border: none;
    border-radius: 999px;
    background: none;
    color: rgba(232, 238, 248, 0.72);
    font: inherit;
    font-size: 12px;
    cursor: pointer;
  }
  .dock-btn:hover {
    background: rgba(255, 255, 255, 0.07);
    color: #f0f4fa;
  }
  .dock-btn.accent {
    color: #a9d3ff;
  }
  .loupe {
    font-size: 14px;
    line-height: 1;
  }
  .sep {
    width: 1px;
    height: 14px;
    background: rgba(255, 255, 255, 0.14);
  }
</style>
