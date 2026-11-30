import type { Contributions } from "@/shell/contributions.ts";
import { ImportPreview } from "./share/import-preview.tsx";
import { BlueprintActions } from "./tab/blueprint-actions.tsx";
import { BlueprintTab } from "./tab/blueprint-tab.tsx";

/** A blueprint's tab and its actions, and the preview of a `.d3b` file dropped or picked anywhere. */
export const contributes: Contributions = {
  editors: { blueprint: { component: BlueprintTab, actions: BlueprintActions } },
  mounted: [{ id: "import-preview", component: ImportPreview }],
};
