<script lang="ts">
  import { onMount } from "svelte";
  import { openItem } from "./api";
  import type { Snapshot } from "./types";

  let { snapshot, onClose }: { snapshot: Snapshot; onClose: () => void } = $props();
  let q = $state("");
  let inputEl = $state<HTMLInputElement | null>(null);

  onMount(() => {
    inputEl?.focus();
  });

  type Result = {
    name: string;
    path: string;
    icon: string | null;
    ext: string;
    where: string;
  };

  const results = $derived.by((): Result[] => {
    const query = q.trim().toLowerCase();
    const seen = new Set<string>();
    const all: Result[] = [];
    for (const c of snapshot.cards) {
      for (const it of c.items) {
        if (seen.has(it.path)) continue;
        seen.add(it.path);
        all.push({ name: it.name, path: it.path, icon: it.icon, ext: it.ext, where: c.title });
      }
    }
    if (!query) return all.slice(0, 8);
    return all.filter((it) => it.name.toLowerCase().includes(query)).slice(0, 12);
  });

  function launch(it: Result): void {
    openItem(it.path);
    onClose();
  }
</script>

<svelte:window
  onkeydown={(e) => {
    if (e.key === "Escape") onClose();
  }}
/>

<div
  class="overlay"
  role="presentation"
  onclick={(e) => {
    if (e.target === e.currentTarget) onClose();
  }}
>
  <div class="panel" role="dialog" aria-modal="true" aria-label="Поиск по столу">
    <div class="searchrow">
      <span class="loupe">⌕</span>
      <input
        bind:value={q}
        bind:this={inputEl}
        placeholder="Поиск по столу…"
        aria-label="Поиск"
        onkeydown={(e) => {
          if (e.key === "Enter" && results[0]) launch(results[0]);
        }}
      />
      <span class="esc">Esc</span>
    </div>
    <div class="list">
      {#if results.length === 0}
        <div class="none">ничего не нашлось</div>
      {/if}
      {#each results as it (it.path)}
        <button class="row" onclick={() => launch(it)} title={it.path}>
          {#if it.icon}
            <img src={it.icon} alt="" />
          {:else}
            <span class="badge">{(it.ext || "?").toUpperCase().slice(0, 3)}</span>
          {/if}
          <span class="name">{it.name}</span>
          <span class="where">{it.where}</span>
        </button>
      {/each}
    </div>
  </div>
</div>

<style>
  .overlay {
    position: fixed;
    inset: 0;
    z-index: 50;
    display: flex;
    justify-content: center;
    align-items: flex-start;
    padding: 12vh 24px 24px;
    background: rgba(5, 8, 14, 0.45);
    -webkit-backdrop-filter: blur(2px);
    backdrop-filter: blur(2px);
    animation: fadeIn calc(160ms * var(--motion, 1)) ease-out both;
  }
  .panel {
    width: 640px;
    max-width: 96vw;
    border-radius: 20px;
    background: linear-gradient(165deg, rgba(30, 35, 48, 0.96), rgba(16, 19, 27, 0.97));
    border: 1px solid rgba(255, 255, 255, 0.12);
    box-shadow:
      0 50px 110px -40px rgba(0, 0, 0, 0.92),
      inset 0 1px 0 rgba(255, 255, 255, 0.08);
    overflow: hidden;
    animation: popIn calc(200ms * var(--motion, 1)) cubic-bezier(0.2, 0.8, 0.2, 1) both;
  }
  .searchrow {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 14px 16px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.07);
  }
  .loupe {
    font-size: 18px;
    color: #8fb6ff;
  }
  input {
    flex: 1;
    background: none;
    border: none;
    outline: none;
    color: #f0f4fa;
    font: inherit;
    font-size: 15px;
    user-select: text;
  }
  input::placeholder {
    color: #6f7a90;
  }
  .esc {
    font-size: 10px;
    padding: 2px 6px;
    border-radius: 6px;
    background: rgba(255, 255, 255, 0.08);
    color: rgba(255, 255, 255, 0.5);
  }
  .list {
    max-height: 46vh;
    overflow-y: auto;
    padding: 6px;
  }
  .none {
    padding: 18px;
    text-align: center;
    font-size: 12.5px;
    color: #6f7a90;
  }
  .row {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 7px 10px;
    border-radius: 10px;
    border: none;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .row:hover {
    background: rgba(255, 255, 255, 0.06);
  }
  .row img {
    width: 24px;
    height: 24px;
    object-fit: contain;
    flex: none;
  }
  .badge {
    width: 24px;
    height: 24px;
    border-radius: 7px;
    display: grid;
    place-items: center;
    font-size: 8px;
    font-weight: 700;
    color: #fff;
    background: #4a566e;
    flex: none;
  }
  .name {
    flex: 1;
    min-width: 0;
    font-size: 13px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .where {
    flex: none;
    font-size: 11px;
    color: #7f8aa3;
  }
@keyframes fadeIn {
    from { opacity: 0; }
    to { opacity: 1; }
  }
@keyframes popIn {
    from { opacity: 0; transform: scale(0.97) translateY(6px); }
    to { opacity: 1; transform: none; }
  }
</style>
