import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { Command, CommandGroup, CommandInput, CommandItem, CommandList } from "@/components/ui/command.tsx";
import { cn } from "@/lib/utils.ts";

/** A choice of the list: its line, and what choosing it does. */
export interface PickerOption {
  /** Unique among the list's options. */
  key: string;
  label: ReactNode;
  icon?: ReactNode;
  /** A second line under the label, such as what a node does. */
  description?: ReactNode;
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

interface PickerSearchProps {
  /** The search's placeholder and name. */
  search: string;
  /** The text searched, which the caller filters its groups by (or asks the back end with). */
  query: string;
  onQuery: (query: string) => void;
  groups: PickerGroup[];
  /** A line above the groups: the data unread, nothing found. */
  notice?: ReactNode;
  /** A word at the search's end, such as the pin a wire was dragged from. */
  searchAside?: ReactNode;
  className?: string;
}

/**
 * The one picker's list (U4): a search, then the groups, each line with its icon, label, description and detail,
 * walked by the arrows and chosen by Enter or a click; it scrolls whatever its length (`main`'s #468). The field's
 * picker opens it under a field; the graph's opens it where a node is to go.
 */
export function PickerSearch({ search, query, onQuery, groups, notice, searchAside, className }: PickerSearchProps) {
  const { t } = useTranslation();
  return (
    <Command shouldFilter={false} loop label={search} className={className}>
      <div className="flex items-center gap-2">
        <div className="min-w-0 flex-1">
          <CommandInput placeholder={search} value={query} onValueChange={onQuery} />
        </div>
        {searchAside}
      </div>
      <CommandList className="max-h-75 min-h-0">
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
                onSelect={option.onSelect}
                className={cn(
                  "data-selected:bg-active text-xs",
                  option.description === undefined ? "h-6" : "items-start py-1",
                )}
              >
                {option.icon}
                {option.description === undefined ? (
                  <span className="truncate">{option.label}</span>
                ) : (
                  <span className="flex min-w-0 flex-col">
                    <span className="text-text">{option.label}</span>
                    <span className="text-text-faint text-small">{option.description}</span>
                  </span>
                )}
                {option.detail !== undefined && (
                  <span className="text-text-faint text-small ml-auto shrink-0">{option.detail}</span>
                )}
              </CommandItem>
            ))}
          </CommandGroup>
        ))}
      </CommandList>
      <p className="text-text-faint border-line text-small border-t px-2 pt-1 text-right">{t("values.pickerKeys")}</p>
    </Command>
  );
}
