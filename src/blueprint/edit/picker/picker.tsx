import i18next from "i18next";
import { useLayoutEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";

import type { ChoiceView_Serialize } from "@/bindings.ts";
import { pinLabel } from "@/blueprint/node/pin-label.ts";
import { type PickerGroup, PickerSearch } from "@/components/picker/picker-search.tsx";
import { nodeWord } from "@/i18n/node-words.ts";
import { cn } from "@/lib/utils.ts";
import { FAMILY_TONE, nodeIcon } from "../../graph-look.ts";
import type { LinkEnd } from "../link-check.ts";
import { pickerChoices } from "./picker-choices.ts";

interface PickerProps {
  /** Where it opens, in pixels from the graph's top left corner. */
  at: { x: number; y: number };
  choices: readonly ChoiceView_Serialize[];
  /** The pin a wire dropped on the ground came from, if it did. */
  dragged: LinkEnd | null;
  /** That pin's label as its node draws it, "Alors 2"; its kind's label when not given. */
  draggedLabel?: string;
  /** The blueprint's variables' and functions' names by id, as the player reads them. */
  names: ReadonlyMap<string, string>;
  onPick: (choice: ChoiceView_Serialize) => void;
  onClose: () => void;
}

/** A choice's sentence, its holes left open, and its description, in the player's language. */
function said(choice: ChoiceView_Serialize, names: ReadonlyMap<string, string>): [string, string] {
  const t = i18next.t;
  switch (choice.does) {
    case "get":
      return [names.get(choice.variable) ?? choice.variable, t("blueprint.picker.get")];
    case "set":
      return [t("blueprint.set", { name: names.get(choice.variable) ?? choice.variable }), t("blueprint.picker.set")];
    case "call":
      return [names.get(choice.function) ?? choice.function, t("blueprint.picker.call")];
    case "kind": {
      // A kind of N inputs is named by its word, "ET", its sentence being only its inputs joined.
      const sentence = nodeWord(`kinds.${choice.kind}.word`) ?? nodeWord(`kinds.${choice.kind}.sentence`);
      return [
        sentence === null ? choice.kind : sentence.replace(/\{\{\w+\}\}/g, "…"),
        nodeWord(`kinds.${choice.kind}.description`) ?? "",
      ];
    }
  }
}

/**
 * The picker (`docs/bot.md`, "In the app"; the prototype's card, the owner's choices of 2026-11-16): a search, then
 * "Often here" and every choice by family, each its sentence and description, an action the bot does not do yet tagged
 * with its step; with a wire dragged, only what its pin fits. The arrows and Enter choose, Escape closes.
 */
export function Picker({ at, choices, dragged, draggedLabel, names, onPick, onClose }: PickerProps) {
  const { t } = useTranslation();
  const card = useRef<HTMLDivElement>(null);
  const [search, setSearch] = useState("");
  const words = (choice: ChoiceView_Serialize) => said(choice, names).join(" ");
  const { often, all } = pickerChoices(choices, dragged, search, words);

  // Placed by its ref, as the World's labels are, kept inside the graph, and focused without scrolling the tab to it.
  useLayoutEffect(() => {
    const shown = card.current;
    const room = shown?.parentElement;
    if (shown === null || room === null || room === undefined) {
      return;
    }
    const inside = (wanted: number, size: number, space: number) => Math.max(8, Math.min(wanted, space - size - 8));
    shown.style.left = `${inside(at.x, shown.offsetWidth, room.clientWidth)}px`;
    shown.style.top = `${inside(at.y, shown.offsetHeight, room.clientHeight)}px`;
    shown.querySelector("input")?.focus({ preventScroll: true });
  }, [at.x, at.y]);

  // The same choice may be both often here and in its family: each line's key says which group holds it.
  const option = (group: string) => (choice: ChoiceView_Serialize, index: number) => {
    const [sentence, description] = said(choice, names);
    const Icon = nodeIcon(choice.family, choice.does === "kind" ? choice.kind : null);
    return {
      key: `${group}:${index}`,
      label: sentence,
      description: description === "" ? undefined : description,
      icon: (
        <Icon
          aria-hidden="true"
          size={14}
          strokeWidth={1.5}
          className={cn("mt-0.5 shrink-0", FAMILY_TONE[choice.family ?? "flow"])}
        />
      ),
      detail: choice.fromStep === null ? undefined : t("blueprint.fromStep", { step: choice.fromStep }),
      onSelect: () => onPick(choice),
    };
  };
  const groups: PickerGroup[] = [
    ...(often.length > 0
      ? [{ key: "often", heading: t("blueprint.picker.often"), options: often.map(option("often")) }]
      : []),
    ...all.map(([family, inFamily]) => ({
      key: family,
      heading: t(`blueprint.picker.family.${family}`),
      options: inFamily.map(option(family)),
    })),
  ];
  const none = often.length === 0 && all.every(([, inFamily]) => inFamily.length === 0);

  return (
    <div
      ref={card}
      role="dialog"
      aria-label={t("blueprint.picker.title")}
      className="bg-bar border-line absolute z-10 flex max-h-[min(380px,calc(100%-16px))] w-85 flex-col rounded-md border text-xs shadow-lg"
      onKeyDown={(event) => {
        if (event.key === "Escape") {
          onClose();
        }
      }}
    >
      <PickerSearch
        search={t("blueprint.picker.search")}
        query={search}
        onQuery={setSearch}
        groups={groups}
        notice={none ? t("blueprint.picker.none") : undefined}
        searchAside={
          dragged !== null && (
            <span className="text-text-faint text-small shrink-0 pr-2">
              {t("blueprint.picker.after", { pin: draggedLabel ?? pinLabel(dragged.pin.id) })}
            </span>
          )
        }
        className="min-h-0 flex-1 bg-transparent"
      />
    </div>
  );
}
