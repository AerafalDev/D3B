import { create } from "zustand";

import { commands, events, type HistoryEntry, type HistoryError } from "@/bindings.ts";
import { isTauri } from "@/lib/tauri.ts";
import { useLayout } from "@/shell/layout-store.ts";
import { useEditors } from "@/shell/parts/editor-store.ts";

/** The most entries a character's History holds in memory and shows, the oldest dropped first. */
export const MOST = 2_000;

/** The History's id among the panel's views. */
export const HISTORY_VIEW = "history";

/** A character picked in the History view, and the tab active then: the pick holds until another tab is. */
export interface Picked {
  key: string;
  tab: string | null;
}

/** A character's History in the view: being read (with what was heard meanwhile), read, or not read and why. */
export type HistoryRead =
  | { state: "reading"; heard: HistoryEntry[] }
  /** `first` numbers the entries in order since the History was read, the first kept's, so that each keeps its own. */
  | { state: "read"; entries: HistoryEntry[]; first: number }
  | { state: "failed"; error: HistoryError };

interface HistoryStore {
  /** Each character's History, read from its journal the first time it is shown and heard since, by its key. */
  histories: Record<string, HistoryRead>;
  /** The character picked in the History view in place of the active tab's; `null` follows the active tab. */
  picked: Picked | null;
  /** Shows the character `key`'s History while the tab active now stays so. */
  pick: (key: string) => void;
  /** Entries the back end told were added to the character `key`'s History. */
  heard: (key: string, entries: HistoryEntry[]) => void;
  /** Reads the character `key`'s last 24 hours, once: a History read or being read is kept. */
  read: (key: string) => Promise<void>;
  /** Hears the entries added; returns what stops hearing. */
  follow: () => () => void;
}

/** The last [`MOST`] of `entries`, the first of which was numbered `first`, and the first kept's number. */
function kept(entries: HistoryEntry[], first = 0): { entries: HistoryEntry[]; first: number } {
  const dropped = Math.max(0, entries.length - MOST);
  return { entries: entries.slice(dropped), first: first + dropped };
}

/**
 * The journal read, then what was heard while it was read and is not in it: the writer may have written an entry
 * heard before the read or not yet, so one is left out only when the read holds the same.
 */
export function merged(read: HistoryEntry[], heard: HistoryEntry[]): HistoryEntry[] {
  const written = new Set(read.map((entry) => JSON.stringify(entry)));
  return kept([...read, ...heard.filter((entry) => !written.has(JSON.stringify(entry)))]).entries;
}

export const useHistory = create<HistoryStore>((set, get) => ({
  histories: {},
  picked: null,

  pick: (key) => set({ picked: { key, tab: useEditors.getState().active } }),

  heard: (key, entries) =>
    set((store) => {
      const history = store.histories[key];
      // A History not shown yet is read whole when it is; one that failed shows its failure.
      if (history === undefined || history.state === "failed") {
        return store;
      }
      const next: HistoryRead =
        history.state === "reading"
          ? { state: "reading", heard: [...history.heard, ...entries] }
          : { state: "read", ...kept([...history.entries, ...entries], history.first) };
      return { histories: { ...store.histories, [key]: next } };
    }),

  read: async (key) => {
    const before = get().histories[key];
    if (before !== undefined && before.state !== "failed") {
      return;
    }
    set((store) => ({ histories: { ...store.histories, [key]: { state: "reading", heard: [] } } }));
    let next: (heard: HistoryEntry[]) => HistoryRead;
    try {
      const entries = await commands.characterHistory(key);
      next = (heard) => ({ state: "read", entries: merged(entries, heard), first: 0 });
    } catch (error) {
      // The command rejects with its typed error; anything else is a bug, said as it came.
      const failure = error as HistoryError;
      const typed = typeof failure?.kind === "string" ? failure : { kind: "notRead" as const, reason: String(error) };
      next = () => ({ state: "failed", error: typed });
    }
    set((store) => {
      const now = store.histories[key];
      const heard = now?.state === "reading" ? now.heard : [];
      return { histories: { ...store.histories, [key]: next(heard) } };
    });
  },

  follow: () => {
    if (!isTauri()) {
      return () => {};
    }
    let live = true;
    const unlisten = events.historyAdded.listen((event) => {
      if (live) {
        get().heard(event.payload.key, event.payload.entries);
      }
    });
    return () => {
      live = false;
      void unlisten.then((stop) => stop());
    };
  },
}));

// A pick holds while its tab stays active: another tab, or the same one again later, shows its own character.
useEditors.subscribe((editors, before) => {
  if (editors.active !== before.active && useHistory.getState().picked !== null) {
    useHistory.setState({ picked: null });
  }
});

/** Shows the panel on the character `key`'s History, as a click on its run's status line asks (the owner, 2026-12-01). */
export function revealHistory(key: string): void {
  useHistory.getState().pick(key);
  useLayout.getState().showPanelView(HISTORY_VIEW);
}
