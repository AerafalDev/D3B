import { ArrowUpRight, ChevronRight, RotateCcw, X } from "lucide-react";
import { useEffect, useId, useState } from "react";
import { useTranslation } from "react-i18next";

import type { VariableView_Serialize as VariableView } from "@/bindings.ts";
import { type BlueprintSummary, useLibrary } from "@/blueprint/blueprints-store.ts";
import { givenText } from "@/blueprint/given-text.ts";
import { blueprintName, openBlueprint } from "@/blueprint/tab/open-blueprint.ts";
import { type PlayedCharacter, usePlayed } from "@/characters/played/played-store.ts";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select.tsx";
import { cn } from "@/lib/utils.ts";
import { SettingEditor } from "@/values/editors/setting-editor.tsx";
import { shapedText } from "@/values/value-text.ts";
import { type SettingGroup, settingGroups } from "./setting-groups.ts";

/** The list's value for "no blueprint": no blueprint's id holds a space. */
const NONE = " none";

interface CharacterSettingsProps {
  /** The character's key, `<server>-<id>`, as its file and its connection's view name it. */
  characterKey: string;
}

/**
 * A character's blueprint and its settings, at the top of its tab, live or offline (`docs/bot.md`, "In the app"; the
 * prototype's layout, the owner's choices of 2026-11-16): the blueprint in a list, none at first, an arrow opening it;
 * then each variable it sets per character, the character's own value marked by a bar and reset in one click. Above
 * them, until the player closes it, a notice of the values a new version of D3B's blueprint could not keep (the
 * owner, 2026-11-16). The settings come in groups (ADR 0060): the blueprint's own, then each block under its name, its
 * advanced settings folded under « Avancé » until one holds a value of the character's own.
 */
export function CharacterSettings({ characterKey }: CharacterSettingsProps) {
  const { t } = useTranslation();
  const character = usePlayed((store) => store.played.find((one) => one.key === characterKey));
  const blueprints = useLibrary((store) => store.blueprints);
  const setBlueprint = usePlayed((store) => store.setBlueprint);
  const dismissDropped = usePlayed((store) => store.dismissDropped);
  if (character === undefined) {
    // Not remembered yet: its file is written as soon as the game says who it is.
    return null;
  }
  const blueprint = blueprints.find((one) => one.id === character.blueprint);

  return (
    <section aria-label={t("settings.title")} className="flex flex-col gap-3">
      <div className="flex flex-col gap-1">
        <span className="text-text-muted text-xs">{t("settings.blueprint")}</span>
        <div className="flex gap-1">
          <Select
            value={character.blueprint ?? NONE}
            onValueChange={(chosen) => void setBlueprint(character, chosen === NONE ? null : chosen)}
          >
            <SelectTrigger
              size="sm"
              aria-label={t("settings.blueprint")}
              className="border-input bg-bar h-6.5 min-w-0 flex-1 gap-1.5 rounded px-2 text-xs data-[size=sm]:h-6.5"
            >
              <SelectValue>
                {character.blueprint !== null && blueprint === undefined
                  ? t("settings.missing", { id: character.blueprint })
                  : undefined}
              </SelectValue>
            </SelectTrigger>
            <SelectContent>
              <SelectItem value={NONE} className="text-xs">
                {t("settings.none")}
              </SelectItem>
              {blueprints.map((one) => (
                <SelectItem key={one.id} value={one.id} className="text-xs">
                  {blueprintName(one)}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
          <button
            type="button"
            disabled={blueprint === undefined}
            aria-label={t("settings.open")}
            title={t("settings.open")}
            onClick={() => blueprint !== undefined && openBlueprint(blueprint.id, blueprintName(blueprint))}
            className="text-text-muted hover:bg-hover focus-visible:outline-focus flex size-6.5 shrink-0 items-center justify-center rounded hover:text-white focus-visible:outline-1 disabled:opacity-40"
          >
            <ArrowUpRight aria-hidden="true" size={16} strokeWidth={1.5} />
          </button>
        </div>
      </div>
      {blueprint !== undefined && character.dropped.length > 0 && (
        <Dropped blueprint={blueprint} dropped={character.dropped} onClose={() => void dismissDropped(character)} />
      )}
      {blueprint !== undefined &&
        settingGroups(blueprint.variables).map((group) => (
          <Group key={group.block ?? ""} group={group} character={character} blueprint={blueprint} />
        ))}
    </section>
  );
}

interface GroupProps {
  group: SettingGroup;
  character: PlayedCharacter;
  blueprint: BlueprintSummary;
}

/** A group of settings: a block's name above its rows, and its advanced ones folded while all hold the default. */
function Group({ group, character, blueprint }: GroupProps) {
  const { t } = useTranslation();
  const differs = group.advanced.some((variable) => character.settings[variable.id] !== undefined);
  // Unfolded while a value differs, and left so once it no longer does, so that a reset never folds the row it was in.
  const [open, setOpen] = useState(differs);
  useEffect(() => {
    if (differs) {
      setOpen(true);
    }
  }, [differs]);
  const shown = open || differs;
  const row = (variable: VariableView) => (
    <SettingRow key={variable.id} character={character} blueprint={blueprint} variable={variable} />
  );
  return (
    // A fieldset, so that its legend names the block's group for a screen reader.
    <fieldset className="m-0 flex min-w-0 flex-col gap-3 border-0 p-0">
      {group.block !== null && (
        <legend className="text-text-faint text-small tracking-label mb-3 p-0 font-semibold uppercase">
          {t(`blocks.${group.block}.name` as never)}
        </legend>
      )}
      {group.visible.map(row)}
      {group.advanced.length > 0 && (
        <button
          type="button"
          aria-expanded={shown}
          // Still reached by the keyboard and read, while a value of its own holds it open.
          aria-disabled={differs}
          onClick={() => !differs && setOpen(!open)}
          className="text-text-muted hover:text-text focus-visible:outline-focus flex items-center gap-1 self-start rounded text-xs focus-visible:outline-1 disabled:opacity-60"
        >
          <ChevronRight aria-hidden="true" size={14} strokeWidth={1.5} className={shown ? "rotate-90" : undefined} />
          {t("settings.advanced", { count: group.advanced.length })}
        </button>
      )}
      {shown && group.advanced.map(row)}
    </fieldset>
  );
}

interface DroppedProps {
  blueprint: BlueprintSummary;
  dropped: string[];
  onClose: () => void;
}

/** The settings whose values the blueprint's new version could not keep, named as the player reads them. */
function Dropped({ blueprint, dropped, onClose }: DroppedProps) {
  const { t, i18n } = useTranslation();
  // A setting gone keeps its name while the translations still hold it, else its id.
  const names = dropped.map((id) =>
    blueprint.given
      ? givenText(blueprint.id, `variables.${id}.name`, id)
      : (blueprint.variables.find((variable) => variable.id === id)?.name ?? id),
  );
  const settings = new Intl.ListFormat(i18n.language, { type: "conjunction" }).format(names);
  return (
    <div role="status" className="border-input bg-focus/15 flex items-start gap-2 rounded border px-2 py-1.5 text-xs">
      <p className="min-w-0 flex-1">
        {t("settings.dropped", {
          count: dropped.length,
          blueprint: blueprintName(blueprint),
          version: blueprint.version,
          settings,
        })}
      </p>
      <button
        type="button"
        aria-label={t("common.close")}
        title={t("common.close")}
        onClick={onClose}
        className="text-text-muted hover:bg-hover focus-visible:outline-focus flex size-5 shrink-0 items-center justify-center rounded hover:text-white focus-visible:outline-1"
      >
        <X aria-hidden="true" size={14} strokeWidth={1.5} />
      </button>
    </div>
  );
}

interface SettingRowProps {
  character: PlayedCharacter;
  blueprint: BlueprintSummary;
  variable: VariableView;
}

/** One setting: its name, its help on hover, a bar and a reset when the character holds its own value. */
function SettingRow({ character, blueprint, variable }: SettingRowProps) {
  const { t, i18n } = useTranslation();
  const setSetting = usePlayed((store) => store.setSetting);
  const read = (path: string, fallback: string) =>
    blueprint.given ? givenText(blueprint.id, path, fallback) : fallback;
  const name = read(`variables.${variable.id}.name`, variable.name);
  const help = read(`variables.${variable.id}.help`, variable.help);
  // A variable that only borrows a block's id leaves the block's value, dormant, where it is (ADR 0060).
  const own = variable.reserved === true ? undefined : character.settings[variable.id];
  const reset = t("settings.reset", { value: shapedText(variable, variable.default, i18n.language) });
  // A value the character has not set is its blueprint's, said greyed with its source (ADR 0060); none to say while
  // the blueprint gives no default and the character must choose.
  const inherited = own === undefined && variable.default !== null;
  const source = useId();

  return (
    <div className="relative flex flex-col gap-1">
      {own !== undefined && (
        <span aria-hidden="true" className="bg-focus absolute top-px bottom-px -left-2 w-0.5 rounded-xs" />
      )}
      <div className="flex h-4.5 items-center justify-between">
        <span className="flex min-w-0 items-baseline gap-1.5">
          <span className="text-text-muted text-xs" title={help === "" ? undefined : help}>
            {name}
          </span>
          {inherited && (
            <span id={source} className="text-text-muted text-small truncate">
              {t("settings.source", { blueprint: blueprintName(blueprint) })}
            </span>
          )}
        </span>
        {own !== undefined && (
          <button
            type="button"
            aria-label={reset}
            title={reset}
            onClick={() => void setSetting(character, variable.id, null)}
            className="text-text-muted hover:bg-hover focus-visible:outline-focus flex size-5 items-center justify-center rounded hover:text-white focus-visible:outline-1"
          >
            <RotateCcw aria-hidden="true" size={14} strokeWidth={1.5} />
          </button>
        )}
      </div>
      {/* A group described by the source, so that a screen reader entering it hears the value is the blueprint's. */}
      <fieldset
        aria-label={name}
        aria-describedby={inherited ? source : undefined}
        className={cn("m-0 min-w-0 border-0 p-0", inherited && "opacity-70 focus-within:opacity-100")}
      >
        <SettingEditor
          variable={variable}
          value={own ?? variable.default}
          onChange={(value) => setSetting(character, variable.id, value)}
          who={character.name}
          label={name}
        />
      </fieldset>
    </div>
  );
}
