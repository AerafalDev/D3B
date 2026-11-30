import type { Contributions } from "@/shell/contributions.ts";
import { Inspector } from "./inspector.tsx";
import { InspectorHeader } from "./inspector-header.tsx";
import { usePanelOpening } from "./use-panel-opening.ts";

// Renders nothing: it holds the panel's opening as a connected character's tab becomes active.
function PanelOpening() {
  usePanelOpening();
  return null;
}

/** The Protocol view, in the panel with Advanced tools, and its opening. */
export const contributes: Contributions = {
  panelViews: [
    {
      id: "protocol",
      order: 10,
      title: "inspector.title",
      component: Inspector,
      header: InspectorHeader,
      advanced: true,
    },
  ],
  mounted: [{ id: "panel-opening", component: PanelOpening }],
};
