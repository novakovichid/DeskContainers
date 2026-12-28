<script lang="ts">
  import { onMount } from "svelte";
  import { createPortal, deleteCard, updateCard } from "./api";
  import type { CardView, Snapshot, ViewMode } from "./types";

  let {
    mode,
    card = null,
    onClose,
    onDone,
  }: {
    mode: "create" | "edit";
    card?: CardView | null;
    onClose: () => void;
    onDone: (s: Snapshot) => void;
  } = $props();

  let title = $state(card?.title ?? "");
  let path = $state(card?.path ?? "");
  let viewMode = $state<ViewMode>(card?.viewMode ?? "hybrid");
  let error = $state("");
  let saving = $state(false);
  let pathEl = $state<HTMLInputElement | null>(null);

  onMount(() => {
    pathEl?.focus();
  });

  async function submit(): Promise<void> {
    if (saving) return;
    saving = true;
    error = "";
    try {
      if (mode === "create") {
        onDone(await createPortal({ title: title.trim(), path: path.trim(), viewMode }));
      } else if (card) {
        onDone(await updateCard(card.id, { title: title.trim() || card.title, path: path.trim(), viewMode }));
      }
    } catch (e) {
      error = String(e);
    } finally {
      saving = false;
    }
  }

  async function remove(): Promise<void> {
    if (!card) return;
    saving = true;
    try {
      onDone(await deleteCard(card.id));
    } catch (e) {
      error = String(e);
    } finally {
      saving = false;
    }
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
  <div class="dialog" role="dialog" aria-modal="true" aria-label={mode === "create" ? "Новый портал" : "Настройки портала"}>
    <div class="dhead">
      <div class="dico">{mode === "create" ? "＋" : "⋯"}</div>
      <div>
        <div class="dtitle">{mode === "create" ? "Новый портал" : "Настройки портала"}</div>
        <div class="dsub">Портал — живое зеркало папки: что лежит в папке, то и видно в карточке.</div>
      </div>
      <button class="dx" onclick={onClose} aria-label="Закрыть">✕</button>
    </div>

    <div class="field">
      <div class="flabel"><span>Папка на диске</span></div>
      <input
        class="input"
        bind:value={path}
        bind:this={pathEl}
        placeholder="C:\Users\User\Downloads"
        onkeydown={(e) => {
          if (e.key === "Enter") void submit();
        }}
      />
    </div>

    <div class="field">
      <div class="flabel"><span>Название</span><small>пусто — возьмём имя папки</small></div>
      <input class="input" bind:value={title} placeholder="Загрузки" maxlength="60" />
    </div>

    <div class="field">
      <div class="flabel"><span>Вид</span></div>
      <div class="seg">
        <button class={viewMode === "tile" ? "on" : ""} onclick={() => (viewMode = "tile")}>Плитка</button>
        <button class={viewMode === "list" ? "on" : ""} onclick={() => (viewMode = "list")}>Список</button>
        <button class={viewMode === "hybrid" ? "on" : ""} onclick={() => (viewMode = "hybrid")}>Гибрид</button>
      </div>
    </div>

    {#if error}<div class="error">{error}</div>{/if}

    <div class="dfoot">
      {#if mode === "edit"}
        <button class="btn-danger" onclick={remove} disabled={saving}>Удалить портал</button>
      {:else}
        <div class="foot-hint">Файлы не копируются — карточка показывает папку как есть.</div>
      {/if}
      <div class="btns">
        <button class="btn-ghost" onclick={onClose}>Отмена</button>
        <button class="btn-primary" onclick={submit} disabled={saving}>{mode === "create" ? "Создать портал" : "Сохранить"}</button>
      </div>
    </div>
  </div>
</div>

<style>
  .overlay {
    position: fixed;
    inset: 0;
    z-index: 50;
    display: grid;
    place-items: center;
    padding: 24px;
    background: rgba(5, 8, 14, 0.52);
    -webkit-backdrop-filter: blur(1.5px);
    backdrop-filter: blur(1.5px);
    user-select: text;
    animation: fadeIn calc(160ms * var(--motion, 1)) ease-out both;
  }
  .dialog {
    width: 560px;
    max-width: 96vw;
    border-radius: 22px;
    padding: 18px 22px 16px;
    background: linear-gradient(165deg, rgba(30, 35, 48, 0.95), rgba(16, 19, 27, 0.97));
    border: 1px solid rgba(255, 255, 255, 0.12);
    box-shadow:
      0 50px 110px -40px rgba(0, 0, 0, 0.92),
      inset 0 1px 0 rgba(255, 255, 255, 0.08);
    color: #eef1f6;
    animation: popIn calc(200ms * var(--motion, 1)) cubic-bezier(0.2, 0.8, 0.2, 1) both;
  }
  .dhead {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-bottom: 12px;
  }
  .dico {
    width: 34px;
    height: 34px;
    border-radius: 10px;
    display: grid;
    place-items: center;
    background: rgba(240, 180, 74, 0.16);
    color: #ffd591;
    font-size: 17px;
  }
  .dtitle {
    font-size: 16px;
    font-weight: 600;
  }
  .dsub {
    font-size: 11.5px;
    color: #7f8aa3;
    margin-top: 1px;
  }
  .dx {
    margin-left: auto;
    background: none;
    border: none;
    color: #6f7a90;
    font-size: 16px;
    cursor: pointer;
  }
  .field {
    margin-bottom: 11px;
  }
  .flabel {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    font-size: 12px;
    color: #aab6cb;
    margin-bottom: 6px;
  }
  .flabel small {
    font-size: 11px;
    color: #6f7a90;
  }
  .input {
    width: 100%;
    display: block;
    background: rgba(10, 13, 20, 0.72);
    border: 1px solid rgba(255, 255, 255, 0.1);
    border-radius: 12px;
    padding: 9px 13px;
    color: #eef2f9;
    font: inherit;
    font-size: 13px;
    outline: none;
  }
  .input:focus {
    border-color: rgba(110, 160, 255, 0.6);
    box-shadow: 0 0 0 3px rgba(90, 140, 255, 0.15);
  }
  .seg {
    display: inline-flex;
    background: #171c27;
    border-radius: 10px;
    padding: 3px;
    gap: 2px;
  }
  .seg button {
    font: inherit;
    font-size: 12px;
    padding: 4px 11px;
    border-radius: 8px;
    border: none;
    background: transparent;
    color: #8794ab;
    cursor: pointer;
  }
  .seg button.on {
    background: rgba(90, 140, 255, 0.24);
    color: #d6e5ff;
    box-shadow: inset 0 0 0 1px rgba(120, 180, 255, 0.35);
  }
  .error {
    font-size: 12px;
    color: #ff9a9a;
  }
  .dfoot {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 14px;
    margin-top: 10px;
    padding-top: 12px;
    border-top: 1px solid rgba(255, 255, 255, 0.07);
  }
  .foot-hint {
    font-size: 11px;
    color: #6f7a90;
  }
  .btns {
    display: flex;
    gap: 8px;
  }
  .btn-ghost,
  .btn-primary,
  .btn-danger {
    font: inherit;
    font-size: 12.5px;
    padding: 8px 16px;
    border-radius: 10px;
    cursor: pointer;
  }
  .btn-ghost {
    color: #aab6cb;
    background: rgba(255, 255, 255, 0.04);
    border: 1px solid rgba(255, 255, 255, 0.08);
  }
  .btn-primary {
    font-weight: 600;
    color: #0b1220;
    background: linear-gradient(150deg, #ffe0a8, #f0b64a);
    border: none;
  }
  .btn-danger {
    color: #ffb4b4;
    background: transparent;
    border: 1px solid rgba(255, 120, 120, 0.25);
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
