import { Crosshair, MapPin, MapPinOff } from "lucide-react";
import { useEffect, useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { openWorld } from "@/atlas/open-world.ts";
import { findSubArea, useWorld } from "@/atlas/world-store.ts";
import { folded, worldTree } from "@/atlas/world-tree.ts";
import { Picker } from "@/components/picker/picker.tsx";
import type { PickerGroup } from "@/components/picker/picker-search.tsx";
import { named } from "@/lib/names.ts";
import { useZones } from "@/zone/zones-store.ts";

/** A Zone's value as a blueprint's file holds it (`bot::variable`): a game's sub-area, or a zone of mine. */
export type ZoneValue = { sub_area: number } | { zone: string };

interface ZoneFieldProps {
  /** The zone chosen, `null` while none is. */
  value: ZoneValue | null;
  onChange: (value: ZoneValue) => void;
  /** Whose Zone it is, as the map's banner says while choosing on it. */
  who: string;
}

/**
 * A Zone setting (the owner's mock-up 12, 2026-11-15), in the one picker (U4): the zone chosen with its area and level;
 * the list, searched as the World view, holds my zones first by name, then the game's sub-areas by area and level; its
 * target, or the list's last line, chooses on the World tab's map.
 */
export function ZoneField({ value, onChange, who }: ZoneFieldProps) {
  const { t, i18n } = useTranslation();
  const read = useWorld((store) => store.read);
  const load = useWorld((store) => store.load);
  const [query, setQuery] = useState("");
  const zones = useZones((store) => store.zones);
  const zonesLoaded = useZones((store) => store.loaded);
  const refreshZones = useZones((store) => store.refresh);
  const mine = useMemo(() => {
    const sought = folded(query.trim());
    return zones
      .filter((zone) => sought === "" || folded(zone.name).includes(sought))
      .sort((a, b) => a.name.localeCompare(b.name));
  }, [zones, query]);
  const atlas = read?.state === "read" ? read.atlas : null;
  const tree = useMemo(
    () => (atlas === null ? [] : worldTree(atlas, i18n.language, query)),
    [atlas, i18n.language, query],
  );

  useEffect(() => {
    void load();
    void refreshZones();
  }, [load, refreshZones]);

  // The latest `onChange`, for a choice on the map that ends after renders with another.
  const latest = useRef(onChange);
  useEffect(() => {
    latest.current = onChange;
  }, [onChange]);

  const chooseOnMap = () => {
    useWorld.getState().startChoosing(who, (subArea) => latest.current({ sub_area: subArea }));
    openWorld();
  };

  // Under my zones, so that it reads as the game's sub-areas', as the list showed it before the one picker.
  const notice =
    read?.state === "failed"
      ? t("world.noData", { reason: read.error.reason })
      : tree.length === 0 && query.trim() !== ""
        ? t("world.nothingFound")
        : undefined;
  const groups: PickerGroup[] = [
    {
      key: "mine",
      heading: t("zone.mine"),
      empty: zonesLoaded && zones.length === 0 && (
        <p className="text-text-faint px-2 pb-1 text-xs">{t("zone.noneField")}</p>
      ),
      options: mine.map((zone) => ({
        key: `zone:${zone.id}`,
        label: zone.name,
        icon: <MapPin aria-hidden="true" size={14} strokeWidth={1.5} className="text-amber" />,
        detail: t("world.maps", { count: zone.maps.length }),
        onSelect: () => onChange({ zone: zone.id }),
      })),
    },
    ...(notice !== undefined
      ? [{ key: "areas", options: [], empty: <p className="text-text-muted px-2 py-1 text-xs">{notice}</p> }]
      : []),
    ...tree.map((area) => ({
      key: `area:${area.id}`,
      heading: area.name,
      options: area.subAreas.map((subArea) => ({
        key: String(subArea.id),
        label: subArea.name,
        icon: subArea.drawn ? (
          <MapPin aria-hidden="true" size={14} strokeWidth={1.5} className="text-teal" />
        ) : (
          <MapPinOff aria-hidden="true" size={14} strokeWidth={1.5} className="text-text-faint" />
        ),
        detail: t("world.level", { level: subArea.level }),
        onSelect: () => onChange({ sub_area: subArea.id }),
      })),
    })),
    {
      key: "map",
      options: [
        {
          key: "map",
          label: t("zone.onMap"),
          icon: <Crosshair aria-hidden="true" size={14} strokeWidth={1.5} />,
          onSelect: chooseOnMap,
        },
      ],
    },
  ];
  return (
    <Picker
      label={t("common.zone")}
      chosen={<ZoneText value={value} />}
      icon={<MapPin aria-hidden="true" size={14} strokeWidth={1.5} className="text-teal shrink-0" />}
      search={t("zone.search")}
      query={query}
      onQuery={setQuery}
      groups={groups}
      aside={
        <button
          type="button"
          aria-label={t("zone.onMap")}
          title={t("zone.onMap")}
          onClick={chooseOnMap}
          className="text-text-muted hover:bg-hover focus-visible:outline-focus flex size-6 shrink-0 items-center justify-center rounded hover:text-white focus-visible:outline-1"
        >
          <Crosshair aria-hidden="true" size={14} strokeWidth={1.5} />
        </button>
      }
    />
  );
}

/** The zone chosen as the field says it: a sub-area's name, its area and level, or a zone of mine's name and maps. */
function ZoneText({ value }: { value: ZoneValue | null }) {
  const { t, i18n } = useTranslation();
  const read = useWorld((store) => store.read);
  const zones = useZones((store) => store.zones);
  const loaded = useZones((store) => store.loaded);
  if (value === null) {
    return <span className="text-text-faint truncate">{t("zone.toChoose")}</span>;
  }
  if ("zone" in value) {
    const zone = zones.find((one) => one.id === value.zone);
    if (zone === undefined) {
      // Before my zones are read, the zone by its id: it is not yet known, rather than gone.
      return loaded ? (
        <span className="text-warning truncate">{t("zone.mineMissing", { id: value.zone })}</span>
      ) : (
        <span className="truncate text-white">{value.zone}</span>
      );
    }
    return (
      <>
        <span className="truncate text-white">{zone.name}</span>
        <span className="text-text-faint text-small truncate">
          {[t("zone.mineOne"), t("world.maps", { count: zone.maps.length })].join(" · ")}
        </span>
      </>
    );
  }
  if (read?.state !== "read") {
    // Without the game data, the sub-area by its number.
    return <span className="truncate text-white">{t("zone.subArea", { id: value.sub_area })}</span>;
  }
  const subArea = findSubArea(read.atlas, value.sub_area);
  if (subArea === undefined) {
    return <span className="text-warning truncate">{t("zone.missing", { id: value.sub_area })}</span>;
  }
  return (
    <>
      <span className="truncate text-white">{named(subArea.name, i18n.language)}</span>
      <span className="text-text-faint text-small truncate">
        {[named(subArea.area.name, i18n.language), t("world.level", { level: subArea.level })].join(" · ")}
      </span>
    </>
  );
}
