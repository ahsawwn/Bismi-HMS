import { Fragment, useEffect, useMemo, useState } from "react";

import { Badge } from "@/shared/components/ui/badge";
import { useAuth } from "@/features/auth/providers/AuthProvider";

import type { DrugOption } from "../api/catalogApi";
import { useComboboxNav } from "../hooks/useComboboxNav";
import { useDrugSearch, useRecordDrugPick } from "../hooks/useCatalog";
import { recentMatches, recordRecent } from "../lib/recentsCache";

function label(drug: DrugOption): string {
  return [drug.name, drug.strength, drug.form].filter(Boolean).join(" ");
}

function dosePreview(drug: DrugOption): string | null {
  const parts = [drug.defaultDosage, drug.defaultDurationDays ? `${drug.defaultDurationDays} days` : null, drug.defaultFrequency].filter(Boolean);
  return parts.length ? `→ ${parts.join(" · ")}` : null;
}

/** Red/amber advisory pill from the catalogue's own label — advisory only,
 * never blocking (CLAUDE.md rule 29); the precise trimester-aware check
 * still runs after a pick via `DrugSafetyNote`. */
function safetyPill(drug: DrugOption) {
  if (drug.pregnancySafe === "avoid") return <Badge variant="destructive" className="h-4 px-1 text-[10px]">⚠ Contraindicated</Badge>;
  if (drug.pregnancySafe === "caution") return <Badge variant="outline" className="h-4 px-1 text-[10px] text-amber-600">Caution</Badge>;
  return null;
}

type Section = { label?: string; items: DrugOption[] };

function groupSections(rows: DrugOption[], recent: DrugOption[]): Section[] {
  const brand = rows.filter((drug) => drug.reason === "brand");
  const generic = rows.filter((drug) => drug.reason === "generic");
  const fallback = rows.filter((drug) => drug.reason === "match");

  const byGeneric = new Map<string, DrugOption[]>();
  for (const drug of generic) {
    const key = drug.genericName ?? "";
    byGeneric.set(key, [...(byGeneric.get(key) ?? []), drug]);
  }

  const sections: Section[] = [];
  if (recent.length) sections.push({ label: "Recent", items: recent });
  if (brand.length) sections.push({ label: "Brand", items: brand });

  const loose: DrugOption[] = [];
  for (const [generic_, items] of byGeneric) {
    if (items.length >= 3) sections.push({ label: `${generic_ || "Generic"} — ${items.length} brands`, items });
    else loose.push(...items);
  }
  const rest = [...loose, ...fallback];
  if (rest.length) sections.push({ label: sections.length ? "More matches" : undefined, items: rest });
  return sections;
}

/**
 * Brand or generic match under a medicine name: brands sharing a generic
 * that has 3+ of them in the current result are grouped under it. A pick
 * fills the name and any empty dose fields; free text stays allowed.
 */
export function DrugSuggestionStrip({
  query,
  pickedId,
  onPick,
}: {
  query: string;
  pickedId: number | null | undefined;
  onPick: (drug: DrugOption) => void;
}) {
  const userId = useAuth().user?.id ?? 0;
  const [dismissed, setDismissed] = useState(false);
  const drugs = useDrugSearch(pickedId ? "" : query);
  const record = useRecordDrugPick();

  useEffect(() => setDismissed(false), [query]);

  const trimmed = query.trim();
  const localRecents = useMemo(() => recentMatches(userId, "drug", trimmed, 3), [userId, trimmed]);
  const serverRows = drugs.data ?? [];
  const serverRecent = serverRows.filter((drug) => drug.reason === "recent");
  const recent: DrugOption[] =
    serverRecent.length > 0
      ? serverRecent
      : localRecents.map((entry) => ({
          id: entry.id,
          name: entry.label,
          genericName: null,
          form: null,
          strength: null,
          defaultDosage: null,
          defaultFrequency: null,
          defaultDurationDays: null,
          defaultInstructions: null,
          pregnancySafe: "unknown",
          isPreferred: false,
          useCount: 0,
          reason: "recent",
        }));

  const sections = useMemo(
    () => groupSections(serverRows.filter((drug) => drug.reason !== "recent").slice(0, 20), recent.slice(0, 3)),
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [drugs.data, recent.length],
  );
  const flatRows = sections.flatMap((section) => section.items);
  const hasMatches = flatRows.length > 0;
  const open = !dismissed && !pickedId && trimmed.length > 0;
  // An extra, always-last row offered when nothing matched: keep typing as a custom medicine.
  const customRowIndex = hasMatches ? -1 : 0;
  const rowCount = hasMatches ? flatRows.length : 1;

  const select = (index: number) => {
    if (index === customRowIndex) {
      setDismissed(true);
      return;
    }
    const drug = flatRows[index];
    if (!drug) return;
    onPick(drug);
    record.mutate({ id: drug.id, query: trimmed });
    recordRecent(userId, "drug", drug.id, drug.name);
    setDismissed(true);
  };

  const activeIndex = useComboboxNav(rowCount, select, open, () => setDismissed(true));

  if (!open) return null;

  if (!hasMatches) {
    return (
      <div className="absolute left-0 right-0 top-full z-20 mt-1 rounded-md border bg-popover p-1 shadow-md" role="listbox" aria-label="Medicine suggestions">
        <button
          type="button"
          role="option"
          aria-selected
          className="w-full rounded bg-accent px-2 py-1.5 text-left text-sm text-accent-foreground"
          onMouseDown={(event) => event.preventDefault()}
          onClick={() => select(0)}
        >
          Add &ldquo;{trimmed}&rdquo; as custom medicine
        </button>
      </div>
    );
  }

  let cursor = 0;
  return (
    <div
      className="absolute left-0 right-0 top-full z-20 mt-1 max-h-80 overflow-auto rounded-md border bg-popover p-1 shadow-md"
      role="listbox"
      aria-label="Medicine suggestions"
    >
      {sections.map((section, sectionIndex) => (
        <Fragment key={sectionIndex}>
          {section.label && <div className="px-2 pb-1 pt-1.5 text-[11px] font-medium text-muted-foreground">{section.label}</div>}
          {section.items.map((drug) => {
            const index = cursor++;
            return (
              <button
                key={drug.id}
                type="button"
                role="option"
                aria-selected={index === activeIndex}
                className={`flex w-full items-center justify-between gap-2 rounded px-2 py-1.5 text-left text-sm ${
                  index === activeIndex ? "bg-accent text-accent-foreground" : "hover:bg-accent/60"
                }`}
                onMouseDown={(event) => event.preventDefault()}
                onClick={() => select(index)}
              >
                <span className="flex min-w-0 flex-col">
                  <span className="flex items-center gap-1.5 truncate">
                    {label(drug)}
                    {drug.isPreferred && <Badge variant="secondary" className="h-4 px-1 text-[10px]">Preferred</Badge>}
                    {safetyPill(drug)}
                  </span>
                  {dosePreview(drug) && <span className="truncate text-xs text-muted-foreground">{dosePreview(drug)}</span>}
                </span>
                {drug.genericName && <span className="shrink-0 text-xs text-muted-foreground">{drug.genericName}</span>}
              </button>
            );
          })}
        </Fragment>
      ))}
    </div>
  );
}
