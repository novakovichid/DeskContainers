<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { listen, type UnlistenFn } from "@tauri-apps/api/event";
  import CategoryDialog from "./lib/CategoryDialog.svelte";
  import Desktop from "./lib/Desktop.svelte";
  import SearchOverlay from "./lib/SearchOverlay.svelte";
  import SettingsPanel from "./lib/SettingsPanel.svelte";
  import type { CardView, Snapshot, ToastItem, WallpaperInfo } from "./lib/types";

  let snapshot = $state<Snapshot | null>(null);
  let dialog = $state<{ mode: "create" } | { mode: "edit"; card: CardView } | null>(null);
  let settingsOpen = $state(false);
  let searchOpen = $state(false);
  let toasts = $state<ToastItem[]>([]);
  let unlisten: UnlistenFn | null = null;

  let toastSeq = 0;

  function pushToast(title: string, sub: string): void {
    const id = ++toastSeq;
    toasts = [...toasts, { id, title, sub }];
    setTimeout(() => dismissToast(id), 6000);
  }

  function dismissToast(id: number): void {
    toasts = toasts.filter((t) => t.id !== id);
  }

  function diffToasts(prev: Snapshot, next: Snapshot): void {
    const prevPaths = new Set<string>();
    for (const c of prev.cards) for (const it of c.items) prevPaths.add(it.path);
    for (const c of next.cards) {
      if (c.kind !== "category") continue;
      for (const it of c.items) {
        if (prevPaths.has(it.path)) continue;
        const sub = it.rule ? `правило ${it.rule}` : "по правилам";
        pushToast(`${it.name} → в «${c.title}»`, sub);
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
    dialog = { mode: "edit", card };
  }

  function onDialogDone(s: Snapshot): void {
    snapshot = s;
    dialog = null;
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
    unlisten = await listen("desktop-changed", () => {
      void refresh();
    });
  });

  onDestroy(() => {
    unlisten?.();
  });
</script>

{#if snapshot}
  <Desktop
    {snapshot}
    {toasts}
    onNewCategory={openCreate}
    onEditCard={openEdit}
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

  {#if settingsOpen}
    <SettingsPanel settings={snapshot.settings} onClose={() => (settingsOpen = false)} onUpdate={applySnapshot} />
  {/if}

  {#if searchOpen}
    <SearchOverlay {snapshot} onClose={() => (searchOpen = false)} />
  {/if}
{/if}
