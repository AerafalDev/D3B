import type { Contributions } from "@/shell/contributions.ts";
import { UpdateItem } from "./update-item.tsx";

/** The offer to restart into a downloaded update, last in the status bar. */
export const contributes: Contributions = {
  statusItems: [{ id: "update", side: "right", order: 10, component: UpdateItem }],
};
