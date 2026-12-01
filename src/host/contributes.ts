import type { Contributions } from "@/shell/contributions.ts";
import { FakeHostItem } from "./fake-host-item.tsx";

/** The fake host's label, first on the left of the status bar, where the app's state is said. */
export const contributes: Contributions = {
  statusItems: [{ id: "fakeHost", side: "left", order: 0, component: FakeHostItem }],
};
