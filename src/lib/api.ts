import { invoke } from "@tauri-apps/api/core";
import type { CardPatch, NewCategory, NewPortal, Settings, Snapshot } from "./types";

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

export function createPortal(portal: NewPortal): Promise<Snapshot> {
  return invoke<Snapshot>("create_portal", { new: portal });
}

export function assignItem(path: string, cardId: string): Promise<Snapshot> {
  return invoke<Snapshot>("assign_item", { path, cardId });
}

export function moveToPortal(path: string, cardId: string): Promise<Snapshot> {
  return invoke<Snapshot>("move_to_portal", { path, cardId });
}

export function importDropped(paths: string[], cardId: string): Promise<Snapshot> {
  return invoke<Snapshot>("import_dropped", { paths, cardId });
}

export function setCollapsed(id: string, collapsed: boolean): Promise<Snapshot> {
  return invoke<Snapshot>("set_collapsed", { id, collapsed });
}

export function collapseAll(collapsed: boolean): Promise<Snapshot> {
  return invoke<Snapshot>("collapse_all", { collapsed });
}

export interface AgentInput {
  enabled: boolean;
  baseUrl: string;
  model: string;
  threshold: number;
  /** null — не менять ключ, "" — очистить, иначе — новый ключ. */
  apiKey: string | null;
}

export function setAgentSettings(input: AgentInput): Promise<Snapshot> {
  return invoke<Snapshot>("set_agent_settings", { input });
}