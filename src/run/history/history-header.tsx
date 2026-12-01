import { useTranslation } from "react-i18next";

import { usePlayed } from "@/characters/played/played-store.ts";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select.tsx";
import { Icon } from "@/icons/icon.tsx";
import { IconButton } from "@/shell/icon-button.tsx";
import { saveBugReport } from "./bug-report.ts";
import { useHistoryCharacter } from "./history-character.ts";
import { useHistory } from "./history-store.ts";

/**
 * What the History adds to the panel's header: the character it shows, the active tab's until another is picked, and
 * the bug report of that character (B9c).
 */
export function HistoryHeader() {
  const { t } = useTranslation();
  const key = useHistoryCharacter();
  const played = usePlayed((store) => store.played);
  const pick = useHistory((store) => store.pick);
  if (played.length === 0) {
    return null;
  }
  return (
    <div className="flex items-center gap-1">
      <Select value={key ?? ""} onValueChange={pick}>
        <SelectTrigger size="sm" aria-label={t("run.history.character")} className="ml-1 h-6 w-48 text-xs">
          <SelectValue placeholder={t("run.history.pick")} />
        </SelectTrigger>
        <SelectContent>
          {played.map((character) => (
            <SelectItem key={character.key} value={character.key} className="text-xs">
              {character.name}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
      {key !== null && (
        <IconButton label={t("run.report.save")} onClick={() => void saveBugReport(key)}>
          <Icon name="bug" />
        </IconButton>
      )}
    </div>
  );
}
