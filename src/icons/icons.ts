import {
  ArrowLeftRight,
  Bug,
  CircleAlert,
  CircleArrowDown,
  Copy,
  FileInput,
  FileOutput,
  FileWarning,
  Globe,
  Library,
  LibraryBig,
  type LucideIcon,
  Map as MapIcon,
  MapPin,
  MapPinned,
  MapPinOff,
  PanelBottom,
  PanelLeft,
  PanelRight,
  Pause,
  Search,
  SquareFunction,
  TriangleAlert,
  User,
  Workflow,
  X,
} from "lucide-react";

/** An icon of the app and, for the few that mark a problem or an offer, its one colour. */
interface AppIcon {
  icon: LucideIcon;
  tone?: string;
}

/**
 * The Lucide icons the app uses, by name (the owner, 2026-11-13: Lucide for every icon). Grey as the text around them
 * but for the colours the owner chose from mock-ups: a warning yellow, an error red, an update orange. The window's buttons
 * draw Windows' own glyphs instead (`src/shell/title-bar/window-glyph.tsx`).
 */
export const icons = {
  arrowLeftRight: { icon: ArrowLeftRight },
  blueprint: { icon: Workflow },
  blueprintFunction: { icon: SquareFunction },
  bug: { icon: Bug },
  close: { icon: X },
  copy: { icon: Copy },
  error: { icon: CircleAlert, tone: "text-destructive" },
  fileExport: { icon: FileOutput },
  fileImport: { icon: FileInput },
  fileWarning: { icon: FileWarning },
  globe: { icon: Globe },
  hints: { icon: MapPinned },
  library: { icon: Library },
  libraryView: { icon: LibraryBig },
  mapPin: { icon: MapPin },
  mapPinOff: { icon: MapPinOff },
  panelBottom: { icon: PanelBottom },
  panelLeft: { icon: PanelLeft },
  panelRight: { icon: PanelRight },
  pause: { icon: Pause },
  search: { icon: Search },
  update: { icon: CircleArrowDown, tone: "text-notice" },
  user: { icon: User },
  warning: { icon: TriangleAlert, tone: "text-warning" },
  worldView: { icon: MapIcon },
} as const satisfies Record<string, AppIcon>;

export type IconName = keyof typeof icons;
