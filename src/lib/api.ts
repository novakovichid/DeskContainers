import { invoke } from "@tauri-apps/api/core";
import type { CardPatch, NewCategory, Settings, Snapshot } from "./types";

export function openItem(path: string): void {
  void invoke("open_item", { path }).catch((e) => console.error("open_item", e));
}

export function revealItem(path: string): void {
  void invoke("reveal_item", { path }).catch((e) => console.error("reveal_item", e));
}

export function createCategory(cat: NewCategory): Promise<Snapshot> {
  return invoke<Snapshot>("create_category", { new: cat });
}

export function updateCard(id: string, patch: CardPatch): Promise<Snapshot> {
  return invoke<Snapshot>("update_card", { id, patch });
}

export function deleteCard(id: string): Promise<Snapshot> {
  return invoke<Snapshot>("delete_card", { id });
}

export function updateSettings(settings: Settings): Promise<Snapshot> {
  return invoke<Snapshot>("update_settings", { settings });
}
