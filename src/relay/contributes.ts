import { createElement } from "react";
import type { Contributions } from "@/shell/contributions.ts";
import { useAppInfo } from "@/shell/status-bar/app-info.ts";
import { RelayItem } from "./relay-item.tsx";

// The relay's item, told the game data's build the status bar knows.
function Relay() {
  const dataBuild = useAppInfo((store) => store.info?.gameBuild ?? null);
  return createElement(RelayItem, { dataBuild });
}

/** The relay's state, first after the app's version in the status bar. */
export const contributes: Contributions = {
  statusItems: [{ id: "relay", side: "left", order: 10, component: Relay }],
};
