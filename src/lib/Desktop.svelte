<script lang="ts">
  import Card from "./Card.svelte";
  import type { Snapshot } from "./types";

  let { snapshot }: { snapshot: Snapshot } = $props();
</script>

<div class="desktop" style:--cols={snapshot.settings.columns}>
  <div class="grid">
    {#each snapshot.cards as card (card.id)}
      <Card {card} settings={snapshot.settings} />
    {/each}

    <div class="slot">
      <div class="card add-card">
        <div class="plus">＋</div>
        <div class="add-text">
          Новая категория<br />
          <span>назови и опиши словами —</span><br />
          <span>остальное сделает сортировка</span>
        </div>
      </div>
      <div class="cap add-cap">＋ категория</div>
    </div>
  </div>
</div>

<style>
  .desktop {
    position: fixed;
    inset: 0;
    padding: 44px 54px 40px;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(var(--cols, 3), minmax(0, 1fr));
    column-gap: 36px;
    row-gap: 16px;
    align-content: start;
    align-items: stretch;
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
    min-height: 200px;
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
</style>
