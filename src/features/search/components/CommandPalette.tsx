import { Fragment, useEffect, useMemo, useState } from "react";
import { useNavigate } from "react-router-dom";
import { Search } from "lucide-react";

import {
  CommandDialog,
  CommandEmpty,
  CommandGroup,
  CommandInput,
  CommandItem,
  CommandList,
  CommandSeparator,
} from "@/shared/components/ui/command";
import { usePermissions } from "@/features/auth/hooks/usePermissions";
import { cn } from "@/shared/lib/utils";
import { useGlobalSearch } from "../hooks/useGlobalSearch";
import { RecentPatientsGroup } from "./RecentPatientsGroup";
import type { SearchKind, SearchResult } from "../schemas/searchSchema";

const groups: Array<{ kind: SearchKind; heading: string }> = [
  { kind: "patient", heading: "Patients" },
  { kind: "visit", heading: "Visits & invoices" },
  { kind: "doctor", heading: "Doctors" },
  { kind: "lab_test", heading: "Lab tests" },
  { kind: "pharmacy_item", heading: "Pharmacy" },
];

/** `compact` renders an icon-only trigger for the collapsed sidebar. */
export function CommandPalette({ compact = false }: { compact?: boolean } = {}) {
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState("");
  const navigate = useNavigate();
  const { canViewBilling } = usePermissions();
  const term = query.trim();
  const results = useGlobalSearch(open ? term : "");

  useEffect(() => {
    function onKeyDown(event: KeyboardEvent) {
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "k") {
        event.preventDefault();
        setOpen((current) => !current);
      }
    }
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);

  const grouped = useMemo(() => {
    const byKind = new Map<SearchKind, SearchResult[]>();
    for (const result of results.data ?? []) {
      // Visit subtitles can contain invoice numbers, which clinical roles must not see.
      const visible = !canViewBilling && result.kind === "visit"
        ? { ...result, subtitle: `#${result.id}` }
        : result;
      const bucket = byKind.get(visible.kind) ?? [];
      bucket.push(visible);
      byKind.set(visible.kind, bucket);
    }
    return byKind;
  }, [results.data, canViewBilling]);

  function handleOpenChange(next: boolean) {
    setOpen(next);
    if (!next) setQuery("");
  }

  function select(result: SearchResult) {
    navigate(result.route);
    handleOpenChange(false);
  }

  return (
    <>
      <button
        type="button"
        onClick={() => setOpen(true)}
        aria-label="Search"
        className={cn(
          "flex w-full items-center gap-3 rounded-md px-3 py-2 text-sm font-medium text-sidebar-foreground transition-colors hover:bg-sidebar-accent hover:text-sidebar-accent-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-sidebar-ring",
          compact && "justify-center px-0",
        )}
      >
        <Search className="size-4" aria-hidden="true" />
        {!compact && "Search"}
        <kbd className={cn("ml-auto rounded border bg-background/50 px-1.5 py-0.5 text-[10px] font-normal", compact && "hidden")}>
          Ctrl K
        </kbd>
      </button>

      <CommandDialog open={open} onOpenChange={handleOpenChange}>
        <CommandInput
          autoFocus
          value={query}
          onValueChange={setQuery}
          placeholder={canViewBilling ? "Search CNIC, phone, name, invoice…" : "Search CNIC, phone, name…"}
        />
        <CommandList>
          {term.length < 2 ? (
            <RecentPatientsGroup
              onSelect={(id) => {
                navigate(`/patients/${id}`);
                handleOpenChange(false);
              }}
            />
          ) : results.isPending ? (
            <CommandEmpty>Searching…</CommandEmpty>
          ) : results.isError ? (
            <CommandEmpty>{results.error.message}</CommandEmpty>
          ) : results.data?.length === 0 ? (
            <CommandEmpty>No matches found.</CommandEmpty>
          ) : (
            <>
              {groups.map(({ kind, heading }, index) => {
                const items = grouped.get(kind);
                if (!items?.length) return null;
                return (
                  <Fragment key={kind}>
                    {index > 0 && <CommandSeparator />}
                    <CommandGroup
                      heading={kind === "visit" && !canViewBilling ? "Visits" : heading}
                    >
                      {items.map((result) => (
                        <CommandItem
                          key={`${result.kind}-${result.id}`}
                          value={`${result.kind}-${result.id}`}
                          onSelect={() => select(result)}
                        >
                          <span className="min-w-0 flex-1 truncate font-medium">{result.title}</span>
                          {result.subtitle && (
                            <span
                              className={cn(
                                "shrink-0 text-xs text-muted-foreground",
                                result.subtitle.length > 30 && "max-w-40 truncate"
                              )}
                            >
                              {result.subtitle}
                            </span>
                          )}
                        </CommandItem>
                      ))}
                    </CommandGroup>
                  </Fragment>
                );
              })}
            </>
          )}
        </CommandList>
      </CommandDialog>
    </>
  );
}
