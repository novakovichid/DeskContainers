<script lang="ts">
  import { onMount } from "svelte";
  import { createCategory, deleteCard, updateCard } from "./api";
  import { globMatch } from "./glob";
  import type { CardView, IconSize, Snapshot, SortMode, ViewMode } from "./types";

  let {
    mode,
    card = null,
    snapshot,
    onClose,
    onDone,
  }: {
    mode: "create" | "edit";
    card?: CardView | null;
    snapshot: Snapshot;
    onClose: () => void;
    onDone: (s: Snapshot) => void;
  } = $props();

  let title = $state(card?.title ?? "");
  let description = $state(card?.description ?? "");
  let rules = $state<string[]>(card ? [...card.rules] : []);
  let ruleInput = $state("");
  let viewMode = $state<ViewMode>(card?.viewMode ?? "hybrid");
  let iconSize = $state<IconSize>(card?.iconSize ?? "m");
  let maxVisible = $state<number>(card?.maxVisible ?? snapshot.settings.maxVisible);
  let sort = $state<SortMode>(card?.sort ?? "new");
  let agent = $state<boolean>(card?.agent ?? true);
  let error = $state("");
  let saving = $state(false);
  let confirmDelete = $state(false);
  let titleEl = $state<HTMLInputElement | null>(null);

  onMount(() => {
    titleEl?.focus();
  });

  function addRule(): void {
    const parts = ruleInput
      .split(/[,\n]/)
      .map((s) => s.trim())
      .filter(Boolean);
    if (parts.length === 0) return;
    for (const p of parts) {
      if (!rules.includes(p)) rules.push(p);
    }
    ruleInput = "";
  }

  function onRuleKey(e: KeyboardEvent): void {
    if (e.key === "Enter" || e.key === ",") {
      e.preventDefault();
      addRule();
    } else if (e.key === "Backspace" && ruleInput === "" && rules.length > 0) {
      rules.pop();
    }
  }

  function removeRule(r: string): void {
    rules = rules.filter((x) => x !== r);
  }

  type PreviewItem = {
    name: string;
    ext: string;
    kind: string;
    path: string;
    icon: string | null;
    rule: string;
  };

  const allItems = $derived(snapshot.cards.flatMap((c) => c.items));

  const matched = $derived.by((): PreviewItem[] => {
    const rs = rules.map((r) => r.trim()).filter(Boolean);
    if (rs.length === 0) return [];
    const seen = new Set<string>();
    const out: PreviewItem[] = [];
    for (const it of allItems) {
      if (seen.has(it.path)) continue;
      const r = rs.find((rule) => globMatch(rule, it.name));
      if (r) {
        seen.add(it.path);
        out.push({ name: it.name, ext: it.ext, kind: it.kind, path: it.path, icon: it.icon, rule: r });
      }
    }
    return out;
  });

  function badge(it: { ext: string; kind: string }): string {
    return it.kind === "folder" ? "DIR" : (it.ext || "?").toUpperCase().slice(0, 3);
  }

  async function submit(): Promise<void> {
    if (saving) return;
    saving = true;
    error = "";
    try {
      const cleanRules = rules.map((r) => r.trim()).filter(Boolean);
      if (mode === "create") {
        const snap = await createCategory({
          title: title.trim(),
          description: description.trim(),
          rules: cleanRules,
          viewMode,
          agent,
        });
        onDone(snap);
      } else if (card) {
        const snap = await updateCard(card.id, {
          title: title.trim() || card.title,
          description: description.trim(),
          rules: cleanRules,
          viewMode,
          iconSize,
          maxVisible,
          sort,
          agent,
        });
        onDone(snap);
      }
    } catch (e) {
      error = String(e);
    } finally {
      saving = false;
    }
  }

  async function remove(): Promise<void> {
    if (!card) return;
    if (!confirmDelete) {
      confirmDelete = true;
      return;
    }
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
  <div class="dialog" role="dialog" aria-modal="true" aria-label={mode === "create" ? "Новая категория" : "Настройки карточки"}>
    <div class="dhead">
      <div class="dico">{mode === "create" ? "＋" : "⋯"}</div>
      <div>
        <div class="dtitle">{mode === "create" ? "Новая категория" : "Настройки карточки"}</div>
        <div class="dsub">{mode === "create" ? "Опиши словами — агент разберётся. Правила ускоряют очевидное." : card?.title}</div>
      </div>
      <button class="dx" onclick={onClose} aria-label="Закрыть">✕</button>
    </div>

    <div class="dbody">
      <div class="col-form">
        <div class="field">
          <div class="flabel"><span>Название</span></div>
          <input
            class="input"
            bind:value={title}
            bind:this={titleEl}
            placeholder="Например, «Учёба»"
            maxlength="60"
            onkeydown={(e) => {
              if (e.key === "Enter") void submit();
            }}
          />
        </div>

        <div class="field">
          <div class="flabel"><span>Что сюда относится</span><small>это читает агент</small></div>
          <textarea class="ta" bind:value={description} placeholder="Учебные материалы: лекции, семинары, конспекты…"></textarea>
        </div>

        <div class="field">
          <div class="flabel"><span>Правила без агента</span><small>мгновенно и бесплатно</small></div>
          <div class="rules">
            {#each rules as r (r)}
              <span class="rule">
                {r}
                <button onclick={() => removeRule(r)} aria-label="Убрать правило">×</button>
              </span>
            {/each}
            <input
              class="rule-input"
              bind:value={ruleInput}
              onkeydown={onRuleKey}
              onblur={addRule}
              placeholder="＋ правило"
              aria-label="Добавить правило"
            />
          </div>
          <div class="hintline">
            Шаблоны по имени: <code>лекц*</code>, <code>*.pptx</code>, <code>*скан*</code>. Enter — добавить, Backspace — убрать последнее.
          </div>
        </div>

        {#if mode === "edit"}
          <div class="grid2">
            <div class="field">
              <div class="flabel"><span>Вид</span></div>
              <div class="seg">
                <button class={viewMode === "tile" ? "on" : ""} onclick={() => (viewMode = "tile")}>Плитка</button>
                <button class={viewMode === "list" ? "on" : ""} onclick={() => (viewMode = "list")}>Список</button>
                <button class={viewMode === "hybrid" ? "on" : ""} onclick={() => (viewMode = "hybrid")}>Гибрид</button>
              </div>
            </div>
            <div class="field">
              <div class="flabel"><span>Размер значков</span></div>
              <div class="seg">
                <button class={iconSize === "s" ? "on" : ""} onclick={() => (iconSize = "s")}>S</button>
                <button class={iconSize === "m" ? "on" : ""} onclick={() => (iconSize = "m")}>M</button>
                <button class={iconSize === "l" ? "on" : ""} onclick={() => (iconSize = "l")}>L</button>
              </div>
            </div>
            <div class="field">
              <div class="flabel"><span>В карточке видно</span></div>
              <div class="stepper">
                <button onclick={() => (maxVisible = Math.max(1, maxVisible - 1))}>−</button>
                <b>{maxVisible}</b>
                <button onclick={() => (maxVisible = Math.min(30, maxVisible + 1))}>＋</button>
              </div>
            </div>
            <div class="field">
              <div class="flabel"><span>Сортировка</span></div>
              <select class="select" bind:value={sort}>
                <option value="new">новые сверху</option>
                <option value="name">по имени</option>
                <option value="type">по типу</option>
              </select>
            </div>
          </div>
        {:else}
          <div class="field">
            <div class="flabel"><span>Вид карточки</span></div>
            <div class="seg">
              <button class={viewMode === "tile" ? "on" : ""} onclick={() => (viewMode = "tile")}>Плитка</button>
              <button class={viewMode === "list" ? "on" : ""} onclick={() => (viewMode = "list")}>Список</button>
              <button class={viewMode === "hybrid" ? "on" : ""} onclick={() => (viewMode = "hybrid")}>Гибрид</button>
            </div>
          </div>
        {/if}

        <div class="switchrow">
          <button class="switch {agent ? 'on' : ''}" onclick={() => (agent = !agent)} aria-label="Спрашивать агента" aria-pressed={agent}></button>
          <div>
            <div class="switch-t">Спрашивать агента, если правила не сработали</div>
            <div class="switch-s">Агенту уходит только имя файла. Подключим на этапе M4 — пока это только настройка.</div>
          </div>
        </div>
      </div>

      <div class="preview">
        <div class="pv-head"><b>Что уже подходит</b><span>по правилам</span></div>
        {#if matched.length === 0}
          <div class="pv-empty">
            {rules.length === 0 ? "Добавь правила — здесь сразу появится, что в них попадёт." : "Пока ничего не подходит."}
          </div>
        {:else}
          {#each matched.slice(0, 8) as it (it.path)}
            <div class="pv-item">
              {#if it.icon}
                <img class="pv-ico" src={it.icon} alt="" />
              {:else}
                <span class="pv-badge">{badge(it)}</span>
              {/if}
              <span class="pv-name">{it.name}</span>
              <span class="why">{it.rule}</span>
            </div>
          {/each}
          {#if matched.length > 8}
            <div class="pv-more">и ещё {matched.length - 8}…</div>
          {/if}
        {/if}
        <div class="pv-summary">
          <span>Возьмёт <b>{matched.length}</b> объектов</span><span>по правилам</span>
        </div>
      </div>
    </div>

    {#if error}<div class="error">{error}</div>{/if}

    <div class="dfoot">
      {#if mode === "edit"}
        <button class="btn-danger" onclick={remove} disabled={saving}>{confirmDelete ? "Точно удалить?" : "Удалить категорию"}</button>
      {:else}
        <div class="foot-hint">Файлы никуда не переезжают — просто появятся в новой карточке.</div>
      {/if}
      <div class="btns">
        <button class="btn-ghost" onclick={onClose}>Отмена</button>
        <button class="btn-primary" onclick={submit} disabled={saving}>
          {mode === "create" ? "Создать категорию" : "Сохранить"}
        </button>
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
    width: 900px;
    max-width: 96vw;
    border-radius: 24px;
    padding: 20px 24px 18px;
    background: linear-gradient(165deg, rgba(30, 35, 48, 0.94), rgba(16, 19, 27, 0.96));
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
  }
  .dico {
    width: 34px;
    height: 34px;
    border-radius: 10px;
    display: grid;
    place-items: center;
    background: rgba(110, 160, 255, 0.18);
    color: #a9d3ff;
    font-size: 18px;
  }
  .dtitle {
    font-size: 16.5px;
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

  .dbody {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 290px;
    gap: 22px;
    margin-top: 16px;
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

  .input,
  .ta {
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
  .input {
    font-size: 14px;
    font-weight: 500;
  }
  .ta {
    min-height: 68px;
    resize: vertical;
    line-height: 1.5;
    font-size: 12.5px;
  }
  .input:focus,
  .ta:focus {
    border-color: rgba(110, 160, 255, 0.6);
    box-shadow: 0 0 0 3px rgba(90, 140, 255, 0.15);
  }

  .rules {
    display: flex;
    flex-wrap: wrap;
    gap: 7px;
    align-items: center;
  }
  .rule {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 11.5px;
    padding: 4px 6px 4px 10px;
    border-radius: 9px;
    background: #1b2230;
    color: #a9c4ee;
    border: 1px solid rgba(120, 180, 255, 0.2);
    font-family: Consolas, ui-monospace, monospace;
  }
  .rule button {
    background: none;
    border: none;
    color: #7f8aa3;
    cursor: pointer;
    font-size: 13px;
    line-height: 1;
    padding: 0 2px;
  }
  .rule button:hover {
    color: #fff;
  }
  .rule-input {
    min-width: 96px;
    flex: 1;
    background: transparent;
    border: 1px dashed rgba(255, 255, 255, 0.18);
    border-radius: 9px;
    padding: 4px 10px;
    color: #d6deec;
    font: inherit;
    font-size: 12px;
    outline: none;
  }
  .rule-input:focus {
    border-color: rgba(110, 160, 255, 0.55);
  }
  .hintline {
    margin-top: 6px;
    font-size: 11px;
    color: #6f7a90;
  }
  .hintline code {
    color: #9db9e6;
    font-family: Consolas, ui-monospace, monospace;
    font-size: 10.5px;
    background: rgba(120, 180, 255, 0.08);
    padding: 1px 5px;
    border-radius: 5px;
  }

  .grid2 {
    display: grid;
    grid-template-columns: 1fr 1fr;
    column-gap: 16px;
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
    font-weight: 600;
    color: #eef2f9;
  }
  .select {
    background: #171c27;
    border: 1px solid transparent;
    color: #d6deec;
    font: inherit;
    font-size: 12px;
    padding: 5px 10px;
    border-radius: 10px;
    outline: none;
  }

  .switchrow {
    display: flex;
    align-items: flex-start;
    gap: 10px;
    margin-top: 2px;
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
    margin-top: 1px;
    transition: background 0.15s;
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
    transition: transform 0.15s;
  }
  .switch.on {
    background: linear-gradient(150deg, #6b9bff, #3d6fdb);
  }
  .switch.on::after {
    transform: translateX(14px);
    background: #fff;
  }
  .switch-t {
    font-size: 12.5px;
    color: #dfe6f3;
  }
  .switch-s {
    font-size: 11px;
    color: #6f7a90;
    margin-top: 2px;
  }

  .preview {
    background: rgba(10, 13, 20, 0.6);
    border: 1px solid rgba(255, 255, 255, 0.07);
    border-radius: 16px;
    padding: 13px 13px 12px;
    align-self: start;
    max-height: 360px;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }
  .pv-head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    margin-bottom: 4px;
  }
  .pv-head b {
    font-size: 12.5px;
    font-weight: 600;
    color: #e8edf6;
  }
  .pv-head span {
    font-size: 10.5px;
    color: #6f7a90;
  }
  .pv-empty {
    font-size: 11.5px;
    color: #6f7a90;
    line-height: 1.45;
    padding: 10px 2px;
  }
  .pv-item {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 5px 2px;
    border-bottom: 1px dashed rgba(255, 255, 255, 0.06);
    min-width: 0;
  }
  .pv-ico {
    flex: none;
    width: 22px;
    height: 22px;
    object-fit: contain;
  }
  .pv-badge {
    flex: none;
    width: 22px;
    height: 22px;
    border-radius: 6px;
    display: grid;
    place-items: center;
    font-size: 7.5px;
    font-weight: 700;
    color: #fff;
    background: #4a566e;
  }
  .pv-name {
    flex: 1;
    min-width: 0;
    font-size: 12px;
    color: rgba(238, 242, 248, 0.92);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .why {
    flex: none;
    font-size: 9.5px;
    font-weight: 600;
    padding: 2px 6px;
    border-radius: 6px;
    background: rgba(255, 255, 255, 0.07);
    color: #aeb9cd;
    max-width: 84px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .pv-more {
    font-size: 11px;
    color: #6f7a90;
    padding: 5px 2px 0;
  }
  .pv-summary {
    margin-top: auto;
    padding-top: 9px;
    display: flex;
    justify-content: space-between;
    font-size: 11px;
    color: #8d99b0;
  }
  .pv-summary b {
    color: #dfe6f3;
    font-weight: 600;
  }

  .error {
    margin-top: 10px;
    font-size: 12px;
    color: #ff9a9a;
  }

  .dfoot {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 18px;
    margin-top: 12px;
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
    flex: none;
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
    background: linear-gradient(150deg, #a9c8ff, #6b9bff);
    border: none;
    box-shadow: 0 10px 24px -10px rgba(90, 140, 255, 0.7);
  }
  .btn-danger {
    color: #ffb4b4;
    background: transparent;
    border: 1px solid rgba(255, 120, 120, 0.25);
  }
  .btn-danger:hover {
    background: rgba(255, 100, 100, 0.1);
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
