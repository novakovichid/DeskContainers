<script lang="ts">
  import { setAgentSettings, updateSettings } from "./api";
  import type { AgentView, AnimSpeed, CaptionMode, Settings, Snapshot } from "./types";

  let {
    settings,
    agent,
    onClose,
    onUpdate,
  }: {
    settings: Settings;
    agent: AgentView;
    onClose: () => void;
    onUpdate: (s: Snapshot) => void;
  } = $props();

  let columns = $state(settings.columns);
  let maxVisible = $state(settings.maxVisible);
  let caption = $state<CaptionMode>(settings.caption);
  let animations = $state<AnimSpeed>(settings.animations);
  let error = $state("");
  let notice = $state("");

  let aEnabled = $state(agent.enabled);
  let aBaseUrl = $state(agent.baseUrl);
  let aModel = $state(agent.model);
  let aThreshold = $state(agent.threshold);
  let apiKey = $state("");
  let savingKey = $state(false);

  function baseSettings(): Settings {
    return {
      columns,
      maxVisible,
      caption,
      animations,
      learnRules: settings.learnRules,
      agent: { enabled: aEnabled, baseUrl: aBaseUrl, model: aModel, threshold: aThreshold },
    };
  }

  async function apply(patch: Partial<Settings>): Promise<void> {
    if (patch.columns !== undefined) columns = patch.columns;
    if (patch.maxVisible !== undefined) maxVisible = patch.maxVisible;
    if (patch.caption !== undefined) caption = patch.caption;
    if (patch.animations !== undefined) animations = patch.animations;
    try {
      const next: Settings = { ...baseSettings(), ...patch };
      const snap = await updateSettings(next);
      onUpdate(snap);
    } catch (e) {
      error = String(e);
    }
  }

  async function saveAgent(patch: { apiKey?: string | null } = {}): Promise<void> {
    error = "";
    savingKey = patch.apiKey !== undefined;
    try {
      const snap = await setAgentSettings({
        enabled: aEnabled,
        baseUrl: aBaseUrl,
        model: aModel,
        threshold: aThreshold,
        apiKey: patch.apiKey ?? null,
      });
      if (patch.apiKey !== undefined) {
        apiKey = "";
        notice = patch.apiKey === "" ? "Ключ удалён" : "Ключ сохранён (зашифрован Windows)";
        setTimeout(() => (notice = ""), 2500);
      }
      onUpdate(snap);
    } catch (e) {
      error = String(e);
    } finally {
      savingKey = false;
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

    <div class="scroll">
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

      <div class="prow">
        <div class="pl">Анимации</div>
        <div class="seg">
          <button class={animations === "normal" ? "on" : ""} onclick={() => apply({ animations: "normal" })}>Обычно</button>
          <button class={animations === "fast" ? "on" : ""} onclick={() => apply({ animations: "fast" })}>Быстро</button>
          <button class={animations === "off" ? "on" : ""} onclick={() => apply({ animations: "off" })}>Выкл</button>
        </div>
      </div>

      <div class="section-title">Агент</div>

      <div class="prow">
        <div class="pl">Спрашивать агента, если правила не сработали</div>
        <button class="switch {aEnabled ? 'on' : ''}" onclick={() => { aEnabled = !aEnabled; void saveAgent(); }} aria-label="Включить агента" aria-pressed={aEnabled}></button>
      </div>

      <div class="prow">
        <div class="pl">Базовый URL (OpenAI-совместимый)</div>
        <input class="inp wide" bind:value={aBaseUrl} placeholder="https://api.openai.com/v1" onchange={() => saveAgent()} />
      </div>

      <div class="prow">
        <div class="pl">Модель</div>
        <input class="inp wide" bind:value={aModel} placeholder="например, gpt-4.1-mini или deepseek-chat" onchange={() => saveAgent()} />
      </div>

      <div class="prow">
        <div class="pl">Ключ API <span class="keystate">{agent.hasKey ? "· сохранён" : "· не задан"}</span></div>
        <div class="keyrow">
          <input class="inp" type="password" bind:value={apiKey} placeholder={agent.hasKey ? "новый ключ, чтобы заменить" : "sk-…"} autocomplete="off" />
          <button class="btn-small" disabled={savingKey || apiKey.trim() === ""} onclick={() => saveAgent({ apiKey })}>Сохранить</button>
          {#if agent.hasKey}
            <button class="btn-small ghost" disabled={savingKey} onclick={() => saveAgent({ apiKey: "" })}>Очистить</button>
          {/if}
        </div>
      </div>

      <div class="prow">
        <div class="pl">Порог уверенности</div>
        <div class="thr">
          <input type="range" min="0" max="1" step="0.05" bind:value={aThreshold} onchange={() => saveAgent()} />
          <b>{aThreshold.toFixed(2)}</b>
        </div>
      </div>

      <div class="hintline">Агенту уходит только имя файла — без содержимого и пути. Ниже порога — файл остаётся в «Неразобранном».</div>
    </div>

    {#if notice}<div class="notice">{notice}</div>{/if}
    {#if error}<div class="error">{error}</div>{/if}

    <div class="dfoot">
      <div class="hint">Настройки сохраняются сразу в <code>config.json</code>.</div>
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
    animation: fadeIn calc(160ms * var(--motion, 1)) ease-out both;
  }
  @keyframes fadeIn {
    from { opacity: 0; }
    to { opacity: 1; }
  }
  .dialog {
    width: 640px;
    max-width: 96vw;
    max-height: 90vh;
    display: flex;
    flex-direction: column;
    border-radius: 22px;
    padding: 18px 22px 14px;
    background: linear-gradient(165deg, rgba(30, 35, 48, 0.95), rgba(16, 19, 27, 0.97));
    border: 1px solid rgba(255, 255, 255, 0.12);
    box-shadow:
      0 50px 110px -40px rgba(0, 0, 0, 0.92),
      inset 0 1px 0 rgba(255, 255, 255, 0.08);
    color: #eef1f6;
    animation: popIn calc(200ms * var(--motion, 1)) cubic-bezier(0.2, 0.8, 0.2, 1) both;
    user-select: text;
  }
  @keyframes popIn {
    from { opacity: 0; transform: scale(0.97) translateY(6px); }
    to { opacity: 1; transform: none; }
  }
  .dhead {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-bottom: 6px;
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
  .scroll {
    overflow-y: auto;
    padding-right: 4px;
  }
  .prow {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 14px;
    padding: 8px 0;
    border-top: 1px solid rgba(255, 255, 255, 0.06);
  }
  .section-title {
    margin-top: 6px;
    padding-top: 12px;
    border-top: 1px solid rgba(255, 255, 255, 0.09);
    font-size: 11px;
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: #8fb6ff;
  }
  .pl {
    font-size: 12.5px;
    color: #93a0b8;
    flex: none;
  }
  .keystate {
    color: #6f7a90;
    font-size: 11px;
  }
  .seg {
    display: inline-flex;
    background: #171c27;
    border-radius: 10px;
    padding: 3px;
    gap: 2px;
    flex: none;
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
  .stepper {
    display: inline-flex;
    align-items: center;
    background: #171c27;
    border-radius: 10px;
    padding: 2px;
    gap: 2px;
    flex: none;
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
  .switch {
    flex: none;
    position: relative;
    width: 34px;
    height: 20px;
    border-radius: 999px;
    border: none;
    background: #2a3140;
    cursor: pointer;
    transition: background calc(150ms * var(--motion, 1));
  }
  .switch::after {
    content: "";
    position: absolute;
    top: 2px;
    left: 2px;
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background: #9aa7bd;
    transition: transform calc(150ms * var(--motion, 1)), background calc(150ms * var(--motion, 1));
  }
  .switch.on {
    background: linear-gradient(150deg, #6b9bff, #3d6fdb);
  }
  .switch.on::after {
    transform: translateX(14px);
    background: #fff;
  }
  .inp {
    background: rgba(10, 13, 20, 0.72);
    border: 1px solid rgba(255, 255, 255, 0.1);
    border-radius: 10px;
    padding: 6px 10px;
    color: #eef2f9;
    font: inherit;
    font-size: 12.5px;
    outline: none;
    min-width: 0;
  }
  .inp.wide {
    flex: 1;
    max-width: 330px;
  }
  .inp:focus {
    border-color: rgba(110, 160, 255, 0.6);
  }
  .keyrow {
    display: flex;
    gap: 6px;
    align-items: center;
    flex: 1;
    justify-content: flex-end;
    min-width: 0;
  }
  .keyrow .inp {
    max-width: 230px;
    flex: 1;
  }
  .btn-small {
    font: inherit;
    font-size: 11.5px;
    font-weight: 600;
    padding: 6px 10px;
    border-radius: 9px;
    border: none;
    color: #0b1220;
    background: linear-gradient(150deg, #a9c8ff, #6b9bff);
    cursor: pointer;
    white-space: nowrap;
    flex: none;
  }
  .btn-small:disabled {
    opacity: 0.45;
    cursor: default;
  }
  .btn-small.ghost {
    background: transparent;
    color: #aab6cb;
    border: 1px solid rgba(255, 255, 255, 0.12);
  }
  .thr {
    display: inline-flex;
    align-items: center;
    gap: 10px;
    flex: none;
  }
  .thr input {
    width: 150px;
    accent-color: #6b9bff;
  }
  .thr b {
    font-size: 12.5px;
    color: #eef2f9;
    min-width: 30px;
    text-align: right;
  }
  .hintline {
    padding: 6px 0 2px;
    font-size: 11px;
    color: #6f7a90;
  }
  .notice {
    font-size: 12px;
    color: #9fe3b0;
    padding-top: 4px;
  }
  .error {
    font-size: 12px;
    color: #ff9a9a;
    padding-top: 4px;
  }
  .dfoot {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 14px;
    margin-top: 8px;
    padding-top: 10px;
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
    flex: none;
  }
</style>
