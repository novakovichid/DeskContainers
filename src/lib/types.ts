export type ItemKind = "shortcut" | "file" | "folder";
export type ViewMode = "tile" | "list" | "hybrid";
export type CardKind = "category" | "portal" | "inbox";
export type IconSize = "s" | "m" | "l";
export type SortMode = "new" | "name" | "type";
export type CaptionMode = "under" | "inside" | "hidden";

export interface ItemView {
  name: string;
  path: string;
  kind: ItemKind;
  ext: string;
  icon: string | null;
  modifiedMs: number;
  rule: string | null;
  agentConfidence: number | null;
  agentPending: boolean;
}

export interface CardView {
  id: string;
  kind: CardKind;
  title: string;
  description: string;
  rules: string[];
  viewMode: ViewMode;
  iconSize: IconSize;
  maxVisible: number;
  sort: SortMode;
  agent: boolean;
  path: string | null;
  collapsed: boolean;
  items: ItemView[];
  total: number;
}

export type AnimSpeed = "normal" | "fast" | "off";

export interface AgentSettings {
  enabled: boolean;
  baseUrl: string;
  model: string;
  threshold: number;
}

export interface AgentView extends AgentSettings {
  hasKey: boolean;
}

export interface Settings {
  columns: number;
  maxVisible: number;
  caption: CaptionMode;
  learnRules: boolean;
  animations: AnimSpeed;
  agent: AgentSettings;
}

export interface Snapshot {
  cards: CardView[];
  settings: Settings;
  agent: AgentView;
}

export interface WallpaperInfo {
  dataUrl: string | null;
  color: string;
}

export interface NewCategory {
  title: string;
  description: string;
  rules: string[];
  viewMode: ViewMode;
  agent: boolean;
}

export interface NewPortal {
  title: string;
  path: string;
  viewMode: ViewMode;
}

export interface CardPatch {
  title?: string;
  description?: string;
  rules?: string[];
  viewMode?: ViewMode;
  iconSize?: IconSize;
  maxVisible?: number;
  sort?: SortMode;
  agent?: boolean;
  path?: string;
}

export interface ToastItem {
  id: number;
  title: string;
  sub: string;
}
