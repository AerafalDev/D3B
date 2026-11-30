import type { Contributions } from "@/shell/contributions.ts";
import { RunFollow } from "./run-follow.tsx";

/** The characters' runs, heard from the start; their controls are on the characters' tabs. */
export const contributes: Contributions = {
  mounted: [{ id: "run-follow", component: RunFollow }],
};
