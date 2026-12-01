import { useTranslation } from "react-i18next";
import { StatusItem } from "@/shell/status-bar/status-item.tsx";
import { onFakeHost } from "./fake-flag.ts";

/** "Fake host", on the left of the status bar while the page runs on it, so that no one takes its world for the game. */
export function FakeHostItem() {
  const { t } = useTranslation();
  if (!onFakeHost()) {
    return null;
  }
  return <StatusItem className="text-warning" label={t("host.fake")} hover={[[t("host.fakeHover")]]} />;
}
