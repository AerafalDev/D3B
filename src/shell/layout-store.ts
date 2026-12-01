import { create } from "zustand";

/** The parts of the shell the player shows or hides, as in VS Code. */
export type Part = "primarySideBar" | "panel" | "secondarySideBar";

/** A view the activity bar opens in the primary side bar, by the id its area contributes (`contributions.ts`). */
export type ViewId = string;

interface LayoutStore {
  /**
   * Which parts are shown. As in VS Code, the secondary side bar starts hidden (the owner, 2026-11-12); the panel too,
   * until a connected character's tab opens it with Advanced tools on (`src/inspector/use-panel-opening.ts`).
   */
  visible: Record<Part, boolean>;
  /** The view the primary side bar shows. */
  view: ViewId;
  /** The view the panel shows, by its id; `null` for its first one offered. */
  panelView: ViewId | null;
  /** Whether the command palette is open. */
  paletteOpen: boolean;
  toggle: (part: Part) => void;
  setVisible: (part: Part, visible: boolean) => void;
  setPaletteOpen: (open: boolean) => void;
  /** VS Code's activity bar: shows a view in the primary side bar, or hides the side bar when that view is showing. */
  showView: (view: ViewId) => void;
  /** Shows the panel on its view `view`, as a click on its tab or an area asking for it (the History, B9b). */
  showPanelView: (view: ViewId) => void;
}

export const useLayout = create<LayoutStore>((set) => ({
  visible: { primarySideBar: true, panel: false, secondarySideBar: false },
  view: "characters",
  panelView: null,
  paletteOpen: false,
  toggle: (part) => set((store) => ({ visible: { ...store.visible, [part]: !store.visible[part] } })),
  setVisible: (part, visible) =>
    set((store) => (store.visible[part] === visible ? store : { visible: { ...store.visible, [part]: visible } })),
  setPaletteOpen: (paletteOpen) => set({ paletteOpen }),
  showView: (view) =>
    set((store) => {
      const showing = store.visible.primarySideBar && store.view === view;
      return { view, visible: { ...store.visible, primarySideBar: !showing } };
    }),
  showPanelView: (panelView) => set((store) => ({ panelView, visible: { ...store.visible, panel: true } })),
}));
