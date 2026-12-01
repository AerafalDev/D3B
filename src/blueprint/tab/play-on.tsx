import { Play } from "lucide-react";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";

import { type BlueprintSummary, useLibrary } from "@/blueprint/blueprints-store.ts";
import { useCharacters } from "@/characters/character-store.ts";
import { usePlayed } from "@/characters/played/played-store.ts";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu.tsx";
import { useRuns } from "@/run/run-store.ts";
import { blueprintName } from "./open-blueprint.ts";

interface PlayOnProps {
  blueprint: BlueprintSummary;
}

/**
 * « Jouer sur… » in a blueprint's header (E6, the owner, 2026-12-01): a menu of the characters played, those in the game
 * first, the others greyed since a run needs the game. Choosing one plays this blueprint on it in one gesture: a run
 * under way is stopped, the character switches to this blueprint, its block settings kept, and starts it from On start.
 * A blueprint with problems cannot run: the button says so and does nothing.
 */
export function PlayOn({ blueprint }: PlayOnProps) {
  const { t } = useTranslation();
  const played = usePlayed((store) => store.played);
  const views = useCharacters((store) => store.views);
  const blueprints = useLibrary((store) => store.blueprints);
  const runs = useRuns((store) => store.runs);
  const online = new Set(Object.values(views).map((view) => view.key));
  const characters = [...played].sort((a, b) => Number(online.has(b.key)) - Number(online.has(a.key)));
  const problems = blueprint.problems > 0 ? t("blueprint.playOn.problems", { count: blueprint.problems }) : undefined;

  const play = async (key: string) => {
    const character = usePlayed.getState().played.find((one) => one.key === key);
    if (character === undefined) {
      return;
    }
    const { ask } = useRuns.getState();
    const state = useRuns.getState().runs[key]?.state;
    const under = state === "running" || state === "paused";
    const before = blueprints.find((one) => one.id === character.blueprint);
    if (under) {
      await ask(key, character.name, "stop");
    }
    if (character.blueprint !== blueprint.id && !(await usePlayed.getState().setBlueprint(character, blueprint.id))) {
      return;
    }
    if (under && before !== undefined && before.id !== blueprint.id) {
      toast(
        t("blueprint.playOn.switched", {
          name: character.name,
          from: blueprintName(before),
          to: blueprintName(blueprint),
        }),
      );
    }
    await ask(key, character.name, "play");
  };

  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild disabled={problems !== undefined}>
        <button
          type="button"
          title={problems}
          className="hover:bg-hover focus-visible:outline-focus border-input flex items-center gap-1.5 rounded border px-3 py-1 text-xs focus-visible:outline-1 focus-visible:outline-offset-2 disabled:opacity-40"
        >
          <Play aria-hidden="true" size={14} strokeWidth={1.5} className="text-success" />
          {t("blueprint.playOn.label")}
        </button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end" className="min-w-56">
        {characters.length === 0 && <p className="text-text-muted px-2 py-1.5 text-xs">{t("blueprint.playOn.none")}</p>}
        {characters.map((character) => {
          const current = blueprints.find((one) => one.id === character.blueprint);
          const state = runs[character.key]?.state;
          return (
            <DropdownMenuItem
              key={character.key}
              disabled={!online.has(character.key)}
              onSelect={() => void play(character.key)}
              className="flex items-baseline gap-2 text-xs"
            >
              <span className="text-text">{character.name}</span>
              <span className="text-text-faint text-small">
                {t("blueprint.playOn.level", { level: character.level })}
              </span>
              <span className="text-text-muted text-small ml-auto truncate">
                {!online.has(character.key)
                  ? t("blueprint.playOn.offline")
                  : current === undefined
                    ? t("settings.none")
                    : state === "running" || state === "paused"
                      ? t("blueprint.playOn.runs", { blueprint: blueprintName(current) })
                      : blueprintName(current)}
              </span>
            </DropdownMenuItem>
          );
        })}
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
