<script lang="ts">
  import { updateSettings } from "./api";
  import type { CaptionMode, Settings, Snapshot } from "./types";

  let {
    settings,
    onClose,
    onUpdate,
  }: {
    settings: Settings;
    onClose: () => void;
    onUpdate: (s: Snapshot) => void;
  } = $props();

  let columns = $state(settings.columns);
  let maxVisible = $state(settings.maxVisible);
  let caption = $state<CaptionMode>(settings.caption);
  let error = $state("");

  async function apply(next: Partial<Settings>): Promise<void> {
    if (next.columns !== undefined) columns = next.columns;
    if (next.maxVisible !== undefined) maxVisible = next.maxVisible;
    if (next.caption !== undefined) caption = next.caption;
    try {
      const snap = await updateSettings({ columns, maxVisible, caption });
      onUpdate(snap);
    } catch (e) {
      error = String(e);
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
  <div class="dialog" role="dialog" aria-modal="true" aria-label="Настройки стола">
    <div class="dhead">
      <div class="dico">⚙</div>
      <div class="dtitle">Настройки стола</div>
      <button class="dx" onclick={onClose} aria-label="Закрыть">✕</button>
    </div>

    <div class="prow">
      <div class="pl">Колонок</div>
      <div class="seg">
        {#each [2, 3, 4] as n (n)}
          <button class={columns === n ? "on" : ""} onclick={() => apply({ columns: n })}>{n}</button>
        {/each}
      </div>
    </div>

    <div class="prow">
      <div class="pl">Видимых в карточке по умолчанию</div>
      <div class="stepper">
        <button onclick={() => apply({ maxVisible: Math.max(1, maxVisible - 1) })}>−</button>
        <b>{maxVisible}</b>
        <button onclick={() => apply({ maxVisible: Math.min(30, maxVisible + 1) })}>＋</button>
      </div>
    </div>

    <div class="prow">
      <div class="pl">Подпись карточки</div>
      <div class="seg">
        <button class={caption === "under" ? "on" : ""} onclick={() => apply({ caption: "under" })}>Под карточкой</button>
        <button class={caption === "inside" ? "on" : ""} onclick={() => apply({ caption: "inside" })}>Внутри</button>
        <button class={caption === "hidden" ? "on" : ""} onclick={() => apply({ caption: "hidden" })}>Скрыть</button>
      </div>
    </div>

    {#if error}<div class="error">{error}</div>{/if}

    <div class="dfoot">
      <div class="hint">Изменения применяются сразу и сохраняются в <code>config.json</code>.</div>
      <button class="btn-primary" onclick={onClose}>Готово</button>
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
  }
  .dhead {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-bottom: 8px;
  }
  .dico {
    width: 32px;
    height: 32px;
    border-radius: 10px;
    display: grid;
    place-items: center;
    background: rgba(110, 160, 255, 0.18);
    color: #a9d3ff;
    font-size: 16px;
  }
  .dtitle {
    font-size: 16px;
    font-weight: 600;
  }
  .dx {
    margin-left: auto;
    background: none;
    border: none;
    color: #6f7a90;
    font-size: 16px;
    cursor: pointer;
  }
  .prow {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 14px;
    padding: 10px 0;
    border-top: 1px solid rgba(255, 255, 255, 0.06);
  }
  .pl {
    font-size: 12.5px;
    color: #93a0b8;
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
    padding: 4px 12px;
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
  .stepper {
    display: inline-flex;
    align-items: center;
    background: #171c27;
    border-radius: 10px;
    padding: 2px;
    gap: 2px;
  }
  .stepper button {
    width: 26px;
    height: 24px;
    background: none;
    border: none;
    color: #8794ab;
    font-size: 13px;
    cursor: pointer;
  }
  .stepper b {
    min-width: 26px;
    text-align: center;
    font-size: 12.5px;
    color: #eef2f9;
  }
  .error {
    font-size: 12px;
    color: #ff9a9a;
    padding-top: 6px;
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
  .hint {
    font-size: 11px;
    color: #6f7a90;
  }
  .hint code {
    color: #9db9e6;
  }
  .btn-primary {
    font: inherit;
    font-size: 12.5px;
    font-weight: 600;
    padding: 8px 18px;
    border-radius: 10px;
    color: #0b1220;
    background: linear-gradient(150deg, #a9c8ff, #6b9bff);
    border: none;
    cursor: pointer;
  }
</style>
