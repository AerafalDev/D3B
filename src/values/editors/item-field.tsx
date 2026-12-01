import { convertFileSrc } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";

import { commands, type ItemView_Serialize } from "@/bindings.ts";
import { Picker } from "@/components/picker/picker.tsx";
import type { PickerGroup } from "@/components/picker/picker-search.tsx";
import { named } from "@/lib/names.ts";

interface ItemFieldProps {
  /** The item chosen, its id as JSON; `null` while none is. */
  value: string | null;
  /** The item chosen, its id as JSON, saved at once; whether it was kept. */
  onChange: (value: string) => Promise<boolean>;
  label: string;
}

/** How long a search waits for the next key before asking the back end. */
const PAUSE = 150;

function chosenId(json: string | null): number | null {
  if (json === null) {
    return null;
  }
  try {
    const value: unknown = JSON.parse(json);
    return typeof value === "number" ? value : null;
  } catch {
    return null;
  }
}

/**
 * An item (the owner, 2026-11-17), in the one picker (U4): the one chosen shown by its icon, name and level, and a
 * search by name among every item but the invisible ones (Rust's `find_items`), each found with its icon, level and
 * type. Enter takes the line under the cursor, the first of the last search's, never an earlier search's.
 */
export function ItemField({ value, onChange, label }: ItemFieldProps) {
  const { t, i18n } = useTranslation();
  const id = chosenId(value);
  const [chosen, setChosen] = useState<ItemView_Serialize | null>(null);
  useEffect(() => {
    if (id === null) {
      setChosen(null);
      return;
    }
    let live = true;
    commands
      .findItems("", [id])
      .then((found) => live && setChosen(found[0] ?? null))
      // Without the game data, the item is said by its id.
      .catch(() => live && setChosen(null));
    return () => {
      live = false;
    };
  }, [id]);
  const [query, setQuery] = useState("");
  // What the search found for the text typed, `null` while it is asked: Enter never takes an earlier search's.
  const [found, setFound] = useState<ItemView_Serialize[] | null>([]);
  useEffect(() => {
    const wanted = query.trim();
    if (wanted === "") {
      setFound([]);
      return;
    }
    setFound(null);
    let live = true;
    const timer = setTimeout(() => {
      commands
        .findItems(wanted, [])
        .then((items) => live && setFound(items))
        .catch(() => live && setFound([]));
    }, PAUSE);
    return () => {
      live = false;
      clearTimeout(timer);
    };
  }, [query]);
  const pick = (item: ItemView_Serialize) => {
    const before = chosen;
    setFound([]);
    setChosen(item);
    // Refused, the item saved before shows again.
    void onChange(String(item.id)).then((kept) => kept || setChosen(before));
  };
  const name = (item: ItemView_Serialize) => named(item.name, i18n.language) ?? String(item.id);
  const icon = (item: ItemView_Serialize | null) =>
    item?.icon != null ? <img src={convertFileSrc(item.icon)} alt="" className="size-4 shrink-0" /> : undefined;
  const groups: PickerGroup[] = [
    {
      key: "found",
      options: (found ?? []).map((item) => ({
        key: String(item.id),
        label: name(item),
        icon: icon(item),
        detail: t("values.itemKind", { kind: named(item.kind, i18n.language) ?? "", level: item.level }),
        onSelect: () => pick(item),
      })),
    },
  ];
  return (
    <Picker
      label={label}
      chosen={
        id === null ? (
          <span className="text-text-faint truncate">{t("zone.toChoose")}</span>
        ) : (
          <span className="truncate text-white">
            {chosen === null
              ? t("library.value.item", { id })
              : t("values.itemLevel", { name: name(chosen), level: chosen.level })}
          </span>
        )
      }
      icon={icon(chosen)}
      search={t("values.searchItem", { label })}
      query={query}
      onQuery={setQuery}
      groups={groups}
      notice={query.trim() !== "" && found !== null && found.length === 0 ? t("values.noItemFound") : undefined}
    />
  );
}
