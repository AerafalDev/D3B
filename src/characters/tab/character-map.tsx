import { useCallback, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";

import { commands, type MapCells, type MapError } from "@/bindings.ts";
import { reasonOf } from "@/lib/reason.ts";
import { isTauri } from "@/lib/tauri.ts";
import { cn } from "@/lib/utils.ts";
import type { CharacterView } from "../character-store.ts";
import {
  CELL_HEIGHT,
  CELL_WIDTH,
  cellCentre,
  type Floor,
  floors,
  MAP_HEIGHT,
  MAP_WIDTH,
  type MarkKind,
  marks,
} from "./map-marks.ts";

// The owner's style "B" (2026-11-12): discreet diamonds for the ground, a dot per actor, by the tokens of `index.css`.
const FLOOR: Record<Floor, string> = { walkable: "--map-floor", exit: "--map-exit" };
const DOT: Record<MarkKind, string> = {
  me: "--focus",
  player: "--violet",
  monsters: "--warning",
  npc: "--teal",
  resource: "--success",
  harvested: "--map-harvested",
  other: "--text-muted",
};

// A canvas paints with colours, not with variables: a token's value as the page styles `element`.
function colourOf(element: Element): (token: string) => string {
  const style = getComputedStyle(element);
  return (token) => style.getPropertyValue(token).trim();
}

function draw(
  context: CanvasRenderingContext2D,
  cells: MapCells,
  view: CharacterView,
  colour: (token: string) => string,
) {
  context.clearRect(0, 0, MAP_WIDTH, MAP_HEIGHT);
  for (const { cell, floor } of floors(cells)) {
    const { x, y } = cellCentre(cell);
    context.beginPath();
    context.moveTo(x, y - CELL_HEIGHT / 2 + 1);
    context.lineTo(x + CELL_WIDTH / 2 - 1.5, y);
    context.lineTo(x, y + CELL_HEIGHT / 2 - 1);
    context.lineTo(x - CELL_WIDTH / 2 + 1.5, y);
    context.closePath();
    context.fillStyle = colour(FLOOR[floor]);
    context.fill();
  }
  for (const { cell, kind } of marks(cells, view)) {
    const { x, y } = cellCentre(cell);
    const me = kind === "me";
    context.beginPath();
    context.arc(x, y, me ? 6 : 4.5, 0, 2 * Math.PI);
    context.fillStyle = colour(DOT[kind]);
    context.fill();
    context.lineWidth = 2;
    context.strokeStyle = colour("--editor");
    context.stroke();
    if (me) {
      context.beginPath();
      context.arc(x, y, 10, 0, 2 * Math.PI);
      context.lineWidth = 1.5;
      context.strokeStyle = colour("--focus");
      context.globalAlpha = 0.5;
      context.stroke();
      context.globalAlpha = 1;
    }
  }
}

// The legend's dots, the same colours as `DOT`, written out so Tailwind finds them.
const LEGEND = {
  me: "bg-focus",
  player: "bg-violet",
  monsters: "bg-warning",
  npc: "bg-teal",
  resource: "bg-success",
  harvested: "bg-map-harvested",
  other: "bg-text-muted",
} as const;

/**
 * Paints the map into `element` sized `size` (CSS pixels): at the screen's pixel density so the diamonds stay sharp, at
 * the largest scale that fits, centred. Without cells (another map's being read) it leaves the canvas clear, so the
 * last map is not left under the new one's actors.
 */
function paint(
  element: HTMLCanvasElement,
  context: CanvasRenderingContext2D,
  size: { width: number; height: number },
  cells: MapCells | null,
  view: CharacterView,
) {
  const ratio = window.devicePixelRatio || 1;
  // Setting the size clears the canvas and resets its transform.
  element.width = Math.round(size.width * ratio);
  element.height = Math.round(size.height * ratio);
  if (cells === null) {
    return;
  }
  const scale = Math.min(size.width / MAP_WIDTH, size.height / MAP_HEIGHT);
  const left = (size.width - MAP_WIDTH * scale) / 2;
  const top = (size.height - MAP_HEIGHT * scale) / 2;
  context.setTransform(ratio * scale, 0, 0, ratio * scale, left * ratio, top * ratio);
  draw(context, cells, view, colourOf(element));
}

// Why the map's cells were not read, in the back end's words.
function mapFailure(error: unknown, mapId: number): string {
  const failure = error as Partial<MapError> | null;
  return failure?.kind === "noSuchMap" ? `no map ${mapId} in the game data` : reasonOf(error);
}

type Loaded = { mapId: number; cells: MapCells } | { mapId: number; error: string };

/**
 * The character's map in its tab, the owner's style "B": the ground where one walks and the exits as discreet
 * diamonds, from the game data's cells read when the map changes; what stands on it as dots, the character's ringed.
 * In a fight, positions are not read yet, so it says so.
 */
export function CharacterMap({ view }: { view: CharacterView }) {
  const { t } = useTranslation();
  const canvas = useRef<HTMLCanvasElement>(null);
  const box = useRef<HTMLDivElement>(null);
  const mapId = view.place?.at == null ? null : view.place.mapId;
  const [loaded, setLoaded] = useState<Loaded | null>(null);

  useEffect(() => {
    if (mapId === null || !isTauri()) {
      return;
    }
    let live = true;
    commands
      .mapCells(mapId)
      .then((cells) => live && setLoaded({ mapId, cells }))
      .catch((error: unknown) => live && setLoaded({ mapId, error: mapFailure(error, mapId) }));
    return () => {
      live = false;
    };
  }, [mapId]);

  const shown = loaded !== null && loaded.mapId === mapId ? loaded : null;
  const cells = shown !== null && "cells" in shown ? shown.cells : null;

  let notice: string | null = null;
  if (view.fighting === true) {
    notice = t("character.mapFighting");
  } else if (mapId === null) {
    notice = t("character.noPlace");
  } else if (shown !== null && "error" in shown) {
    notice = t("character.mapUnavailable", { error: shown.error });
  }
  const drawn = notice === null;

  // What the next paint draws, kept in refs: a resize repaints every frame without a React render.
  const latest = useRef({ cells, view });
  const size = useRef<{ width: number; height: number } | null>(null);
  const frame = useRef(0);

  const repaint = useCallback(() => {
    cancelAnimationFrame(frame.current);
    frame.current = requestAnimationFrame(() => {
      const element = canvas.current;
      const context = element?.getContext("2d");
      if (element == null || context == null || size.current === null) {
        return;
      }
      paint(element, context, size.current, latest.current.cells, latest.current.view);
    });
  }, []);

  // The map fills its column: its box's size is followed, and the map repainted to fit whenever it changes, as when
  // the window moves to a screen of another pixel density.
  useEffect(() => {
    const element = box.current;
    if (!drawn || element === null || typeof ResizeObserver === "undefined") {
      return;
    }
    const observer = new ResizeObserver(([entry]) => {
      if (entry !== undefined) {
        size.current = { width: entry.contentRect.width, height: entry.contentRect.height };
        repaint();
      }
    });
    observer.observe(element);
    const density = window.matchMedia(`(resolution: ${window.devicePixelRatio || 1}dppx)`);
    density.addEventListener("change", repaint);
    return () => {
      observer.disconnect();
      density.removeEventListener("change", repaint);
      cancelAnimationFrame(frame.current);
    };
  }, [drawn, repaint]);

  useEffect(() => {
    latest.current = { cells, view };
    if (drawn) {
      repaint();
    }
  }, [drawn, cells, view, repaint]);

  return (
    <section
      aria-label={t("character.map")}
      className="border-line bg-bar flex min-h-0 flex-col justify-center gap-3 rounded-[6px] border p-3"
    >
      {drawn ? (
        <>
          <div ref={box} className="relative min-h-0 w-full flex-1">
            <canvas ref={canvas} role="img" aria-label={t("character.map")} className="absolute inset-0 size-full" />
          </div>
          <p className="text-text-muted flex flex-wrap justify-center gap-x-3 gap-y-1 text-xs">
            {(Object.keys(LEGEND) as (keyof typeof LEGEND)[]).map((kind) => (
              <span key={kind} className="flex items-center gap-1.5">
                <span aria-hidden="true" className={cn("size-2 rounded-full", LEGEND[kind])} />
                {t(`character.legend.${kind}`)}
              </span>
            ))}
          </p>
        </>
      ) : (
        <p className="text-text-faint text-center text-xs">{notice}</p>
      )}
    </section>
  );
}
