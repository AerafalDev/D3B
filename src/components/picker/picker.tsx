import { ChevronDown } from "lucide-react";
import { type ReactNode, useState } from "react";
import { useTranslation } from "react-i18next";
import { Command, CommandGroup, CommandInput, CommandItem, CommandList } from "@/components/ui/command.tsx";
import { Popover, PopoverAnchor, PopoverContent, PopoverTrigger } from "@/components/ui/popover.tsx";

/** A choice of the list: its line, and what choosing it does. */
export interface PickerOption {
  /** Unique among the list's options. */
  key: string;
  label: ReactNode;
  icon?: ReactNode;
  /** A short detail at the line's end, such as a level. */
  detail?: ReactNode;
  onSelect: () => void;
}

/** A group of the list, with its heading, or none. */
export interface PickerGroup {
  key: string;
  heading?: string;
  options: PickerOption[];
  /** What the group says when it holds no option, such as that no zone of mine exists. */
  empty?: ReactNode;
}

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
  const { t } = useTranslation();
  const [open, setOpen] = useState(false);
  const choose = (option: PickerOption) => {
    setOpen(false);
    onQuery("");
    option.onSelect();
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
        <Command shouldFilter={false} label={search}>
          <CommandInput placeholder={search} value={query} onValueChange={onQuery} />
          <CommandList className="max-h-75">
            {/* A live region, so that a screen reader hears that nothing was found once a search answers. */}
            <p role="status" aria-live="polite" className="text-text-muted px-2 py-1 text-xs empty:hidden">
              {notice}
            </p>
            {groups.map((group) => (
              <CommandGroup key={group.key} heading={group.heading}>
                {group.options.length === 0 && group.empty}
                {group.options.map((option) => (
                  <CommandItem
                    key={option.key}
                    value={option.key}
                    onSelect={() => choose(option)}
                    className="data-selected:bg-active h-6 text-xs"
                  >
                    {option.icon}
                    <span className="truncate">{option.label}</span>
                    {option.detail !== undefined && (
                      <span className="text-text-faint text-small ml-auto shrink-0">{option.detail}</span>
                    )}
                  </CommandItem>
                ))}
              </CommandGroup>
            ))}
          </CommandList>
          <p className="text-text-faint border-line text-small border-t px-2 pt-1 text-right">
            {t("values.pickerKeys")}
          </p>
        </Command>
      </PopoverContent>
    </Popover>
  );
}
