import { Fragment, useEffect, useMemo, useState } from "react";

import { useAuth } from "@/features/auth/providers/AuthProvider";

import type { NameSuggestion } from "../api/catalogApi";
import { useComboboxNav } from "../hooks/useComboboxNav";
import { useNameSuggestions, useRecordNamePick } from "../hooks/useCatalog";
import { recentMatches, recordRecent } from "../lib/recentsCache";

const GENDER_ICON: Record<string, string> = { male: "♂", female: "♀" };

function highlighted(name: string, prefix: string) {
  if (!prefix || !name.toLowerCase().startsWith(prefix.toLowerCase())) return name;
  return (
    <>
      <strong className="font-semibold">{name.slice(0, prefix.length)}</strong>
      {name.slice(prefix.length)}
    </>
  );
}

/**
 * Completes the last word of a name from the common-names list: an inline
 * dropdown anchored under the input (which keeps focus and keyboard input
 * the whole time — see useComboboxNav). ↑/↓ moves the highlight, Enter picks
 * it, Tab picks it and still moves to the next field, Esc closes the
 * dropdown without touching what was typed.
 */
export function NameSuggestionStrip({
  value,
  gender,
  onPick,
}: {
  value: string;
  gender: string | null;
  onPick: (next: string) => void;
}) {
  const userId = useAuth().user?.id ?? 0;
  const [dismissed, setDismissed] = useState(false);
  const genderFilter = gender === "male" || gender === "female" ? gender : null;
  const names = useNameSuggestions(value, genderFilter);
  const record = useRecordNamePick();

  const words = value.trimEnd().split(/\s+/);
  const lastWord = words[words.length - 1] ?? "";

  useEffect(() => setDismissed(false), [value]);

  const localRecents = useMemo(() => recentMatches(userId, "name", lastWord, 3), [userId, lastWord]);
  const serverRows = (names.data ?? []).filter((item) => item.name.toLowerCase() !== lastWord.toLowerCase());
  const serverRecent = serverRows.filter((item) => item.reason === "recent");
  const matches = serverRows.filter((item) => item.reason !== "recent").slice(0, 7);

  const recent: NameSuggestion[] =
    serverRecent.length > 0
      ? serverRecent
      : localRecents.map((entry) => ({ id: entry.id, name: entry.label, gender: null, nameType: null, frequency: 0, reason: "recent" }));

  const rows = [...recent.slice(0, 3), ...matches];
  const open = !dismissed && lastWord.trim().length > 0 && rows.length > 0;

  const select = (index: number) => {
    const item = rows[index];
    if (!item) return;
    onPick([...words.slice(0, -1), item.name].join(" ") + " ");
    record.mutate({ id: item.id, query: lastWord });
    recordRecent(userId, "name", item.id, item.name);
    setDismissed(true);
  };

  const activeIndex = useComboboxNav(rows.length, select, open, () => setDismissed(true));

  if (!open) return null;

  return (
    <div
      className="absolute left-0 right-0 top-full z-20 mt-1 max-h-72 overflow-auto rounded-md border bg-popover p-1 shadow-md"
      role="listbox"
      aria-label="Name suggestions"
    >
      {recent.length > 0 && <div className="px-2 pb-1 pt-0.5 text-[11px] font-medium text-muted-foreground">Recent</div>}
      {rows.map((item, index) => (
        <Fragment key={`${item.reason}-${item.id}`}>
          {index === recent.slice(0, 3).length && recent.length > 0 && matches.length > 0 && (
            <div className="px-2 pb-1 pt-1.5 text-[11px] font-medium text-muted-foreground">Matches</div>
          )}
          <button
            type="button"
            role="option"
            aria-selected={index === activeIndex}
            className={`flex w-full items-center gap-2 rounded px-2 py-1.5 text-left text-sm ${
              index === activeIndex ? "bg-accent text-accent-foreground" : "hover:bg-accent/60"
            }`}
            onMouseDown={(event) => event.preventDefault()}
            onClick={() => select(index)}
          >
            <span className="w-3 shrink-0 text-muted-foreground">{(item.gender && GENDER_ICON[item.gender]) || "·"}</span>
            <span className="truncate">{highlighted(item.name, lastWord)}</span>
          </button>
        </Fragment>
      ))}
    </div>
  );
}
