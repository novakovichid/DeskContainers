import { invoke } from "@tauri-apps/api/core";

export function openItem(path: string): void {
  void invoke("open_item", { path }).catch((e) => console.error("open_item", e));
}

export function revealItem(path: string): void {
  void invoke("reveal_item", { path }).catch((e) => console.error("reveal_item", e));
}
