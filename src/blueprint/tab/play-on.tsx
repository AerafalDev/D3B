import { Play } from "lucide-react";
import { useId, useState } from "react";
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

/** How long the gesture waits for the back end to say a run stopped before it gives up (ADR 0022: no wait unbounded). */
export const STOPPED_WITHIN = 5000;

/** Whether the run of `key` is under way: running or paused. */
function underWay(key: string): boolean {
  const state = useRuns.getState().runs[key]?.state;
  return state === "running" || state === "paused";
}

/**
 * Resolves once the run of `key` is told stopped, or `false` past `within` ms: Stop is queued to the character's actor,
 * and a Play sent before it is handled would only resume the run Stop then ends.
 */
function stopped(key: string, within: number): Promise<boolean> {
  return new Promise((resolve) => {
    if (!underWay(key)) {
      resolve(true);
      return;
    }
    const timer = setTimeout(() => {
      stop();
      resolve(false);
    }, within);
    const stop = useRuns.subscribe(() => {
      if (!underWay(key)) {
        clearTimeout(timer);
        stop();
        resolve(true);
      }
    });
  });
}

interface PlayOnProps {
  blueprint: BlueprintSummary;
}

/**
 * « Jouer sur… » in a blueprint's header (E6, the owner, 2026-12-01): a menu of the characters played, those in the game
 * first, the others greyed since a run needs the game. Choosing one plays this blueprint on it in one gesture, each step
 * after the one before is taken: a run under way is stopped and told stopped, the character switches to this blueprint,
 * its block settings kept, and starts it from On start. A blueprint with problems cannot run: the button says why and
 * opens nothing, still reached by the keyboard.
 */
export function PlayOn({ blueprint }: PlayOnProps) {
  const { t } = useTranslation();
  const played = usePlayed((store) => store.played);
  const views = useCharacters((store) => store.views);
  const blueprints = useLibrary((store) => store.blueprints);
  const runs = useRuns((store) => store.runs);
  const running = useRuns((store) => store.blueprints);
  const [open, setOpen] = useState(false);
  const why = useId();
  const online = new Set(Object.values(views).map((view) => view.key));
  const characters = [...played].sort((a, b) => Number(online.has(b.key)) - Number(online.has(a.key)));
  const problems = blueprint.problems > 0 ? t("blueprint.playOn.problems", { count: blueprint.problems }) : undefined;
  // What a character runs: its run's own copy while one is under way, which a choice made since does not change.
  const ranBy = (key: string, chosen: string | null) =>
    blueprints.find((one) => one.id === (underWay(key) ? (running[key] ?? chosen) : chosen));

  const play = async (key: string) => {
    const character = usePlayed.getState().played.find((one) => one.key === key);
    if (character === undefined) {
      return;
    }
    const { ask } = useRuns.getState();
    const before = underWay(key) ? ranBy(key, character.blueprint) : undefined;
    if (before !== undefined) {
      if (!(await ask(key, character.name, "stop"))) {
        return;
      }
      if (!(await stopped(key, STOPPED_WITHIN))) {
        toast.error(t("blueprint.playOn.notStopped", { name: character.name }));
        return;
      }
    }
    if (character.blueprint !== blueprint.id && !(await usePlayed.getState().setBlueprint(character, blueprint.id))) {
      return;
    }
    if (!(await ask(key, character.name, "play"))) {
      return;
    }
    if (before !== undefined && before.id !== blueprint.id) {
      toast(
        t("blueprint.playOn.switched", {
          name: character.name,
          from: blueprintName(before),
          to: blueprintName(blueprint),
        }),
      );
    }
  };

  return (
    <DropdownMenu open={open} onOpenChange={(next) => setOpen(next && problems === undefined)}>
      <DropdownMenuTrigger asChild>
        <button
          type="button"
          aria-disabled={problems !== undefined}
          aria-describedby={problems === undefined ? undefined : why}
          title={problems}
          className="hover:bg-hover focus-visible:outline-focus border-input flex items-center gap-1.5 rounded border px-3 py-1 text-xs focus-visible:outline-1 focus-visible:outline-offset-2 aria-disabled:opacity-40"
        >
          <Play aria-hidden="true" size={14} strokeWidth={1.5} className="text-success" />
          {t("blueprint.playOn.label")}
          {problems !== undefined && (
            <span id={why} className="sr-only">
              {problems}
            </span>
          )}
        </button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end" className="min-w-56">
        {characters.length === 0 && <p className="text-text-muted px-2 py-1.5 text-xs">{t("blueprint.playOn.none")}</p>}
        {characters.map((character) => {
          const current = ranBy(character.key, character.blueprint);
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
                    : state === "running"
                      ? t("blueprint.playOn.runs", { blueprint: blueprintName(current) })
                      : state === "paused"
                        ? t("blueprint.playOn.paused", { blueprint: blueprintName(current) })
                        : blueprintName(current)}
              </span>
            </DropdownMenuItem>
          );
        })}
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
