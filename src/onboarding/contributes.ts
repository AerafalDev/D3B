import type { Contributions } from "@/shell/contributions.ts";
import { FirstSteps, useFirstStepsShown } from "./first-steps.tsx";

/** The first steps, in the editor area's watermark while one is still to do. */
export const contributes: Contributions = {
  welcome: [{ id: "firstSteps", component: FirstSteps, useShown: useFirstStepsShown }],
};
