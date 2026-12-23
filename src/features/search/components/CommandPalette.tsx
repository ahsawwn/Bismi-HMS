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
import { OPEN_COMMAND_PALETTE } from "../lib/openCommandPalette";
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

/** Top-bar search trigger plus the Ctrl+K dialog. Mounted once, in the shell. */
export function CommandPalette() {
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
    const onOpen = () => setOpen(true);
    window.addEventListener("keydown", onKeyDown);
    window.addEventListener(OPEN_COMMAND_PALETTE, onOpen);
    return () => {
      window.removeEventListener("keydown", onKeyDown);
      window.removeEventListener(OPEN_COMMAND_PALETTE, onOpen);
    };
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
        title="Search (Ctrl+K)"
        className="flex h-9 items-center gap-2 rounded-full bg-foreground/5 px-3 text-sm text-muted-foreground transition-colors outline-none hover:bg-foreground/10 hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring"
      >
        <Search className="size-4" aria-hidden="true" />
        <span className="hidden xl:inline">Search</span>
        <kbd className="hidden text-[11px] font-normal xl:inline">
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
