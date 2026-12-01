import { convertFileSrc } from "@tauri-apps/api/core";
import { useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useWorld } from "@/atlas/world-store.ts";
import { folded } from "@/atlas/world-tree.ts";
import { Picker } from "@/components/picker/picker.tsx";
import type { PickerGroup } from "@/components/picker/picker-search.tsx";
import { named } from "@/lib/names.ts";

interface JobFieldProps {
  /** The profession chosen, by the game's job id; `null` while none is. */
  value: number | null;
  onChange: (job: number) => void;
  label: string;
}

/** A profession setting, in the one picker (U4): the professions the game data names, each with its icon, by name. */
export function JobField({ value, onChange, label }: JobFieldProps) {
  const { t, i18n } = useTranslation();
  const read = useWorld((store) => store.read);
  const load = useWorld((store) => store.load);
  const [query, setQuery] = useState("");
  useEffect(() => {
    void load();
  }, [load]);
  const sorted = useMemo(
    () =>
      (read?.state === "read" ? read.atlas.jobs : [])
        .map((job) => ({ ...job, text: named(job.name, i18n.language) ?? String(job.id) }))
        .sort((a, b) => a.text.localeCompare(b.text, i18n.language)),
    [read, i18n.language],
  );
  const chosen = sorted.find((job) => job.id === value);
  const sought = folded(query.trim());
  const icon = (path: string | null) =>
    path !== null ? <img src={convertFileSrc(path)} alt="" className="size-4 shrink-0" /> : undefined;
  const groups: PickerGroup[] = [
    {
      key: "jobs",
      options: sorted
        .filter((job) => sought === "" || folded(job.text).includes(sought))
        .map((job) => ({
          key: String(job.id),
          label: job.text,
          icon: icon(job.icon),
          onSelect: () => onChange(job.id),
        })),
    },
  ];
  return (
    <Picker
      label={label}
      chosen={
        value === null ? (
          <span className="text-text-faint truncate">{t("zone.toChoose")}</span>
        ) : (
          <span className="truncate text-white">{chosen?.text ?? t("settings.job", { id: value })}</span>
        )
      }
      icon={icon(chosen?.icon ?? null)}
      search={t("values.searchJob")}
      query={query}
      onQuery={setQuery}
      groups={groups}
      notice={read?.state === "failed" ? t("world.noData", { reason: read.error.reason }) : undefined}
    />
  );
}
