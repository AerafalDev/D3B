import { Pause, Play, Square } from "lucide-react";
import { useTranslation } from "react-i18next";

import { usePlayed } from "@/characters/played/played-store.ts";
import { IconButton } from "@/shell/icon-button.tsx";
import { useTabCharacter } from "./run-key.ts";
import { type RunCommand, useRuns } from "./run-store.ts";

/**
 * Play, Pause and Stop at the right of a character's tab, as VS Code's run actions (the owner's mock-up of 2026-12-01,
 * variant A). Play waits for a blueprint: with none chosen it says so and does nothing (the owner, 2026-11-30).
 */
export function RunActions({ tab }: { tab: string }) {
  const { t } = useTranslation();
  const key = useTabCharacter(tab);
  const character = usePlayed((store) => store.played.find((one) => one.key === key));
  const ask = useRuns((store) => store.ask);
  if (key === null || character === undefined) {
    return null;
  }
  const playable = character.blueprint !== null;
  const run = (command: RunCommand) => () => void ask(key, character.name, command);
  return (
    <>
      <IconButton
        label={playable ? t("run.play") : t("run.chooseBlueprint")}
        onClick={playable ? run("play") : () => {}}
        className={playable ? "text-success" : "opacity-40"}
      >
        <Play className="size-3.5" aria-hidden="true" />
      </IconButton>
      <IconButton label={t("common.pause")} onClick={run("pause")}>
        <Pause className="size-3.5" aria-hidden="true" />
      </IconButton>
      <IconButton label={t("run.stop")} onClick={run("stop")}>
        <Square className="size-3" aria-hidden="true" />
      </IconButton>
    </>
  );
}
