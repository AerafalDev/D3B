import type { Contributions } from "@/shell/contributions.ts";
import { WorldActions } from "./world-actions.tsx";
import { WorldTab } from "./world-tab.tsx";
import { WorldView } from "./world-view.tsx";

/** The World tab and its actions, and the World view. */
export const contributes: Contributions = {
  editors: { world: { component: WorldTab, actions: WorldActions } },
  sideViews: [{ id: "world", order: 30, icon: "worldView", title: "world.title", component: WorldView }],
};
