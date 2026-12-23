import type { ReactNode } from "react";
import type { Table } from "@tanstack/react-table";
import { Search, X } from "lucide-react";

import { Button } from "@/shared/components/ui/button";
import { Input } from "@/shared/components/ui/input";
import { DataTableFacetedFilter } from "@/shared/components/data-table/DataTableFacetedFilter";
import type { FacetedFilterConfig } from "@/shared/components/data-table/DataTableFacetedFilter";

interface DataTableToolbarProps<TData> {
  table: Table<TData>;
  facetedFilters?: FacetedFilterConfig[];
  searchPlaceholder?: string;
  action?: ReactNode;
}

export function DataTableToolbar<TData>({
  table,
  facetedFilters = [],
  searchPlaceholder = "Search…",
  action,
}: DataTableToolbarProps<TData>) {
  const isFiltered =
    table.getState().columnFilters.length > 0 ||
    Boolean(table.getState().globalFilter);

  function resetFilters() {
    table.resetColumnFilters();
    table.setGlobalFilter("");
  }

  return (
    <div className="flex flex-wrap items-center gap-2">
      <div className="relative w-full sm:w-80">
        <Search className="pointer-events-none absolute top-1/2 left-3.5 size-4 -translate-y-1/2 text-muted-foreground" aria-hidden="true" />
        <Input
          aria-label="Search table"
          placeholder={searchPlaceholder}
          value={(table.getState().globalFilter as string | undefined) ?? ""}
          onChange={(event) => table.setGlobalFilter(event.target.value)}
          className="bg-card pl-10"
        />
      </div>
      {facetedFilters.map((config) => (
        <DataTableFacetedFilter key={config.columnId} table={table} config={config} />
      ))}
      {isFiltered && (
        <Button variant="ghost" size="sm" onClick={resetFilters} className="h-8">
          <X /> Reset
        </Button>
      )}
      {action}
    </div>
  );
}
