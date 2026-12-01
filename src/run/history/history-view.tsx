import { useEffect, useLayoutEffect, useRef } from "react";
import { useTranslation } from "react-i18next";

import type { HistoryError } from "@/bindings.ts";
import { useHistoryCharacter } from "./history-character.ts";
import { HistoryRow } from "./history-row.tsx";
import { useHistory } from "./history-store.ts";

/** How close to the end, in pixels, the list still counts as following it. */
const AT_END = 8;

function failure(error: HistoryError, t: ReturnType<typeof useTranslation>["t"]): string {
  return error.kind === "notRead" ? t("run.history.notRead", { reason: error.reason }) : t(`run.history.${error.kind}`);
}

function Note({ text, again }: { text: string; again?: () => void }) {
  const { t } = useTranslation();
  return (
    <div className="text-text-muted flex flex-1 flex-col items-center justify-center gap-2 px-6 pb-8.75 text-center text-xs">
      <p>{text}</p>
      {again !== undefined && (
        <button type="button" onClick={again} className="text-text hover:underline">
          {t("run.history.again")}
        </button>
      )}
    </div>
  );
}

/**
 * A character's History in the panel (B9b, the owner, 2026-12-01): its last 24 hours as a log, the oldest first, the
 * view following the end until the player scrolls up, as VS Code's output.
 */
export function HistoryView() {
  const { t } = useTranslation();
  const key = useHistoryCharacter();
  const history = useHistory((store) => (key === null ? undefined : store.histories[key]));
  const read = useHistory((store) => store.read);
  const list = useRef<HTMLDivElement>(null);
  const following = useRef(true);

  const unread = history === undefined;
  // Read the first time the character is shown; a failure stays said until the player asks again.
  useEffect(() => {
    if (key !== null && unread) {
      void read(key);
    }
  }, [key, unread, read]);

  const entries = history?.state === "read" ? history.entries : null;
  // A new character shown starts at its end.
  // biome-ignore lint/correctness/useExhaustiveDependencies: the key changing is what resets the following
  useLayoutEffect(() => {
    following.current = true;
  }, [key]);
  useLayoutEffect(() => {
    const element = list.current;
    if (element !== null && following.current && entries !== null) {
      element.scrollTop = element.scrollHeight;
    }
  }, [entries]);

  if (key === null) {
    return <Note text={t("run.history.noCharacter")} />;
  }
  if (history === undefined || history.state === "reading") {
    return <Note text={t("run.history.reading")} />;
  }
  if (history.state === "failed") {
    return <Note text={failure(history.error, t)} again={() => void read(key)} />;
  }
  if (history.entries.length === 0) {
    return <Note text={t("run.history.empty")} />;
  }
  return (
    <div
      ref={list}
      className="min-h-0 flex-1 overflow-y-auto pb-2"
      onScroll={(event) => {
        const element = event.currentTarget;
        following.current = element.scrollHeight - element.scrollTop - element.clientHeight <= AT_END;
      }}
    >
      <ol aria-label={t("run.history.title")}>
        {history.entries.map((entry, index) => (
          // biome-ignore lint/suspicious/noArrayIndexKey: the entry\'s own number since the read, which a drop at the start keeps
          <HistoryRow key={history.first + index} entry={entry} />
        ))}
      </ol>
    </div>
  );
}
