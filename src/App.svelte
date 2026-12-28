<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { listen, type UnlistenFn } from "@tauri-apps/api/event";
  import Desktop from "./lib/Desktop.svelte";
  import type { Snapshot, WallpaperInfo } from "./lib/types";

  let snapshot = $state<Snapshot | null>(null);
  let unlisten: UnlistenFn | null = null;

  async function refresh(): Promise<void> {
    try {
      snapshot = await invoke<Snapshot>("get_snapshot");
    } catch (e) {
      console.error("get_snapshot failed", e);
    }
  }

  onMount(async () => {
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
  <Desktop {snapshot} />
{/if}
