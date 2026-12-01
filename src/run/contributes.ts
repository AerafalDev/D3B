import type { Contributions } from "@/shell/contributions.ts";
import { HistoryHeader } from "./history/history-header.tsx";
import { HISTORY_VIEW } from "./history/history-store.ts";
import { HistoryView } from "./history/history-view.tsx";
import { RunFollow } from "./run-follow.tsx";

/**
 * The characters' runs, heard from the start, their controls on the characters' tabs; and their History, a view of the
 * panel offered without Advanced tools, after the Protocol view (the owner, 2026-12-01).
 */
export const contributes: Contributions = {
  panelViews: [
    {
      id: HISTORY_VIEW,
      order: 20,
      title: "run.history.title",
      component: HistoryView,
      header: HistoryHeader,
      advanced: false,
    },
  ],
  mounted: [{ id: "run-follow", component: RunFollow }],
};
