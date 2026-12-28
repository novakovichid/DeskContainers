<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { listen, type UnlistenFn } from "@tauri-apps/api/event";
  import CategoryDialog from "./lib/CategoryDialog.svelte";
  import Desktop from "./lib/Desktop.svelte";
  import PortalDialog from "./lib/PortalDialog.svelte";
  import SearchOverlay from "./lib/SearchOverlay.svelte";
  import SettingsPanel from "./lib/SettingsPanel.svelte";
  import { assignItem, collapseAll, importDropped, moveToPortal, setCollapsed } from "./lib/api";
  import type { CardView, Snapshot, ToastItem, WallpaperInfo } from "./lib/types";

  let snapshot = $state<Snapshot | null>(null);
  let dialog = $state<{ mode: "create" } | { mode: "edit"; card: CardView } | null>(null);
  let portalDialog = $state<{ mode: "create" } | { mode: "edit"; card: CardView } | null>(null);
  let settingsOpen = $state(false);
  let searchOpen = $state(false);
  let toasts = $state<ToastItem[]>([]);
  let newPaths = $state<Set<string>>(new Set());
  let unlisteners: UnlistenFn[] = [];

  let toastSeq = 0;

  $effect(() => {
    if (snapshot) {
      document.documentElement.dataset.motion = snapshot.settings.animations || "normal";
    }
  });

  function pushToast(title: string, sub: string): void {
    const id = ++toastSeq;
    toasts = [...toasts, { id, title, sub }];
    setTimeout(() => dismissToast(id), 6000);
  }

  function dismissToast(id: number): void {
    toasts = toasts.filter((t) => t.id !== id);
  }

  function markFresh(path: string): void {
    const next = new Set(newPaths);
    next.add(path);
    newPaths = next;
    setTimeout(() => {
      const n = new Set(newPaths);
      n.delete(path);
      newPaths = n;
    }, 3200);
  }

  function assignmentMap(s: Snapshot): Map<string, string> {
    const m = new Map<string, string>();
    for (const c of s.cards) for (const it of c.items) m.set(it.path, c.id);
    return m;
  }

  function diffToasts(prev: Snapshot, next: Snapshot): void {
    const prevAssign = assignmentMap(prev);
    for (const c of next.cards) {
      for (const it of c.items) {
        const was = prevAssign.get(it.path);
        if (was === c.id) continue;
        if (c.kind === "category") {
          if (was === undefined || was === "inbox") {
            markFresh(it.path);
            const sub = it.rule
              ? `правило ${it.rule}`
              : it.agentConfidence != null
                ? `агент · ${it.agentConfidence.toFixed(2)}`
                : "по правилам";
            pushToast(`${it.name} → в «${c.title}»`, sub);
          } else {
            markFresh(it.path);
          }
        } else if (c.kind === "inbox" && was === undefined) {
          markFresh(it.path);
        }
      }
    }
  }

  async function refresh(): Promise<void> {
    try {
      const next = await invoke<Snapshot>("get_snapshot");
      if (snapshot) diffToasts(snapshot, next);
      snapshot = next;
    } catch (e) {
      console.error("get_snapshot failed", e);
    }
  }

  function applySnapshot(s: Snapshot): void {
    snapshot = s;
  }

  function openCreate(): void {
    dialog = { mode: "create" };
  }

  function openEdit(card: CardView): void {
    if (card.kind === "portal") portalDialog = { mode: "edit", card };
    else dialog = { mode: "edit", card };
  }

  function onDialogDone(s: Snapshot): void {
    snapshot = s;
    dialog = null;
    portalDialog = null;
  }

  async function onReassign(path: string, cardId: string): Promise<void> {
    try {
      const s = await assignItem(path, cardId);
      if (snapshot) diffToasts(snapshot, s);
      snapshot = s;
    } catch (e) {
      console.error("assign_item", e);
      pushToast("Не получилось перенести", String(e));
    }
  }

  async function onPortalDrop(path: string, cardId: string): Promise<void> {
    try {
      snapshot = await moveToPortal(path, cardId);
    } catch (e) {
      console.error("move_to_portal", e);
      pushToast("Не получилось перенести в портал", String(e));
    }
  }

  async function onToggleCollapse(card: CardView, collapsed: boolean): Promise<void> {
    try {
      snapshot = await setCollapsed(card.id, collapsed);
    } catch (e) {
      console.error("set_collapsed", e);
    }
  }

  async function onCollapseAll(): Promise<void> {
    if (!snapshot) return;
    const anyExpanded = snapshot.cards.some((c) => c.kind !== "inbox" && !c.collapsed);
    try {
      snapshot = await collapseAll(anyExpanded);
    } catch (e) {
      console.error("collapse_all", e);
    }
  }

  async function handleExternalDrop(paths: string[], pos: { x: number; y: number }): Promise<void> {
    if (!paths.length) return;
    const scale = window.devicePixelRatio || 1;
    const el = document.elementFromPoint(pos.x / scale, pos.y / scale);
    const cardEl = el?.closest("[data-card-id]") as HTMLElement | null;
    const cardId = cardEl?.dataset.cardId ?? "inbox";
    try {
      const s = await importDropped(paths, cardId);
      if (snapshot) diffToasts(snapshot, s);
      snapshot = s;
    } catch (e) {
      console.error("import_dropped", e);
      pushToast("Не получилось принять файлы", String(e));
    }
  }

  onMount(async () => {
    try {
      const wa = await invoke<{ bottom: number }>("work_area");
      document.documentElement.style.setProperty("--taskbar", `${wa.bottom / window.devicePixelRatio}px`);
    } catch (e) {
      console.error("work_area failed", e);
    }
    try {
      const wp = await invoke<WallpaperInfo>("wallpaper_info");
      document.body.style.backgroundColor = wp.color;
      if (wp.dataUrl) {
        document.body.style.backgroundImage = `url("${wp.dataUrl}")`;
      }
    } catch (e) {
      console.error("wallpaper_info failed", e);
    }
    await refresh();
    unlisteners.push(
      await listen("desktop-changed", () => {
        void refresh();
      }),
    );
    unlisteners.push(
      await listen<string>("agent-error", (event) => {
        pushToast("Агент не ответил", String(event.payload).slice(0, 120));
      }),
    );
    unlisteners.push(
      await listen<{ paths: string[]; position: { x: number; y: number } }>("tauri://drag-drop", (event) => {
        void handleExternalDrop(event.payload.paths ?? [], event.payload.position);
      }),
    );
  });

  onDestroy(() => {
    for (const u of unlisteners) u();
    unlisteners = [];
  });
</script>

{#if snapshot}
  <Desktop
    {snapshot}
    {toasts}
    {newPaths}
    onNewCategory={openCreate}
    onNewPortal={() => (portalDialog = { mode: "create" })}
    onEditCard={openEdit}
    {onReassign}
    {onPortalDrop}
    {onToggleCollapse}
    {onCollapseAll}
    onSettings={() => (settingsOpen = true)}
    onSearch={() => (searchOpen = true)}
    onToastClose={dismissToast}
  />

  {#if dialog}
    <CategoryDialog
      mode={dialog.mode}
      card={dialog.mode === "edit" ? dialog.card : null}
      {snapshot}
      onClose={() => (dialog = null)}
      onDone={onDialogDone}
    />
  {/if}

  {#if portalDialog}
    <PortalDialog
      mode={portalDialog.mode}
      card={portalDialog.mode === "edit" ? portalDialog.card : null}
      onClose={() => (portalDialog = null)}
      onDone={onDialogDone}
    />
  {/if}

  {#if settingsOpen}
    <SettingsPanel
      settings={snapshot.settings}
      agent={snapshot.agent}
      onClose={() => (settingsOpen = false)}
      onUpdate={applySnapshot}
    />
  {/if}

  {#if searchOpen}
    <SearchOverlay {snapshot} onClose={() => (searchOpen = false)} />
  {/if}
{/if}
