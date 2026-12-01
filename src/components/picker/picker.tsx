import { ChevronDown } from "lucide-react";
import { type ReactNode, useState } from "react";
import { Popover, PopoverAnchor, PopoverContent, PopoverTrigger } from "@/components/ui/popover.tsx";
import { type PickerGroup, PickerSearch } from "./picker-search.tsx";

interface PickerProps {
  /** The field's accessible name. */
  label: string;
  /** What the field says closed: the choice, or that one is to make. */
  chosen: ReactNode;
  icon?: ReactNode;
  /** The search's placeholder and name. */
  search: string;
  /** The text searched, which the caller filters its groups by (or asks the back end with). */
  query: string;
  onQuery: (query: string) => void;
  groups: PickerGroup[];
  /** A line above the groups: the data unread, nothing found, a search under way. */
  notice?: ReactNode;
  /** A control beside the field, such as choosing on the map. */
  aside?: ReactNode;
}

/**
 * The one picker (U4, the owner's mock-up of 2026-12-01): a field saying the choice, and under it a list searched by
 * name, in groups, each line with its icon and detail, walked by the arrows, chosen by Enter or a click, closed by
 * Escape; the list scrolls whatever its length (`main`'s #468). Every choice among the game's data takes it; a dialog
 * stays for a confirmation, and a menu for a few fixed choices.
 */
export function Picker({ label, chosen, icon, search, query, onQuery, groups, notice, aside }: PickerProps) {
  const [open, setOpen] = useState(false);
  const choose = (select: () => void) => {
    setOpen(false);
    onQuery("");
    select();
  };
  return (
    <Popover
      open={open}
      onOpenChange={(next) => {
        setOpen(next);
        if (!next) {
          onQuery("");
        }
      }}
    >
      <PopoverAnchor asChild>
        <div className="focus-within:border-focus border-input bg-bar flex h-7.5 items-center gap-1 rounded border pr-1 text-xs">
          <PopoverTrigger asChild>
            <button
              type="button"
              role="combobox"
              aria-label={label}
              aria-expanded={open}
              className="flex h-full min-w-0 flex-1 items-center gap-1.5 pl-2 text-left outline-0"
            >
              {icon}
              {chosen}
              <ChevronDown
                aria-hidden="true"
                size={14}
                strokeWidth={1.5}
                className="text-text-muted ml-auto shrink-0"
              />
            </button>
          </PopoverTrigger>
          {aside}
        </div>
      </PopoverAnchor>
      <PopoverContent align="start" className="w-(--radix-popper-anchor-width) min-w-60 p-1">
        <PickerSearch
          search={search}
          query={query}
          onQuery={onQuery}
          notice={notice}
          groups={groups.map((group) => ({
            ...group,
            options: group.options.map((option) => ({ ...option, onSelect: () => choose(option.onSelect) })),
          }))}
        />
      </PopoverContent>
    </Popover>
  );
}
