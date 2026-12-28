import { invoke } from "@tauri-apps/api/core";
import "./styles.css";

type WallpaperInfo = {
  dataUrl: string | null;
  color: string;
};

async function init(): Promise<void> {
  const status = document.getElementById("wp-status");

  try {
    const wp = await invoke<WallpaperInfo>("wallpaper_info");
    document.body.style.backgroundColor = wp.color;
    if (wp.dataUrl) {
      document.body.style.backgroundImage = `url("${wp.dataUrl}")`;
      if (status) status.textContent = "обои: загружены";
    } else {
      if (status) status.textContent = "обои: цвет фона";
    }
  } catch (e) {
    console.error("wallpaper_info failed", e);
    if (status) status.textContent = "обои: ошибка";
  }

  document.getElementById("btn-restore")?.addEventListener("click", () => {
    void invoke("icons_visible", { visible: true });
  });
  document.getElementById("btn-hide")?.addEventListener("click", () => {
    void invoke("icons_visible", { visible: false });
  });
  document.getElementById("btn-exit")?.addEventListener("click", () => {
    void invoke("exit_app");
  });
}

window.addEventListener("DOMContentLoaded", () => {
  void init();
});
