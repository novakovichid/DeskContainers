export type ItemKind = "shortcut" | "file" | "folder";
export type ViewMode = "tile" | "list" | "hybrid";
export type CardKind = "category" | "portal" | "inbox";

export interface ItemView {
  name: string;
  path: string;
  kind: ItemKind;
  ext: string;
  icon: string | null;
  modifiedMs: number;
}

export interface CardView {
  id: string;
  kind: CardKind;
  title: string;
  viewMode: ViewMode;
  items: ItemView[];
  total: number;
}

export interface Settings {
  columns: number;
  maxVisible: number;
  caption: "under" | "inside" | "hidden";
}

export interface Snapshot {
  cards: CardView[];
  settings: Settings;
}

export interface WallpaperInfo {
  dataUrl: string | null;
  color: string;
}
