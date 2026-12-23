import { useState, type ReactNode } from "react";
import {
  flexRender, getCoreRowModel, getFilteredRowModel, getPaginationRowModel,
  getSortedRowModel, useReactTable,
  type ColumnDef, type ColumnFiltersState, type FilterFn,
  type SortingState, type VisibilityState,
} from "@tanstack/react-table";

import { Table, TableHead, TableHeader, TableRow } from "@/shared/components/ui/table";
import { DataTableBody } from "@/shared/components/data-table/DataTableBody";
import { DataTableCsvButton, type CsvExport } from "@/shared/components/data-table/DataTableCsvButton";
import { DataTablePagination } from "@/shared/components/data-table/DataTablePagination";
import { DataTableToolbar } from "@/shared/components/data-table/DataTableToolbar";
import type { FacetedFilterConfig } from "@/shared/components/data-table/DataTableFacetedFilter";
import type { RowContextAction } from "@/shared/components/ui/row-context-menu";

interface DataTableProps<TData, TValue> {
  columns: ColumnDef<TData, TValue>[];
  data: TData[];
  isLoading?: boolean;
  searchKey?: string;
  searchPlaceholder?: string;
  facetedFilters?: FacetedFilterConfig[];
  onRowClick?: (row: TData) => void;
  rowActions?: (row: TData) => RowContextAction[];
  rowActionsLabel?: string;
  /** Adds "Export CSV" for the filtered, sorted rows on every page. */
  csv?: CsvExport<TData>;
  /** Adds an arrow to each row that opens this below it. */
  renderExpanded?: (row: TData) => ReactNode;
}

export function DataTable<TData, TValue>({
  columns,
  data,
  isLoading = false,
  searchKey,
  searchPlaceholder,
  facetedFilters,
  onRowClick,
  rowActions,
  rowActionsLabel,
  csv,
  renderExpanded,
}: DataTableProps<TData, TValue>) {
  const [sorting, setSorting] = useState<SortingState>([]);
  const [columnFilters, setColumnFilters] = useState<ColumnFiltersState>([]);
  const [columnVisibility, setColumnVisibility] = useState<VisibilityState>({});
  const [globalFilter, setGlobalFilter] = useState("");

  const globalFilterFn: FilterFn<TData> = (row, _columnId, value) => {
    const query = String(value).trim().toLowerCase();
    if (!query) return true;
    if (searchKey) {
      return String(row.getValue(searchKey) ?? "").toLowerCase().includes(query);
    }
    // CNICs and phones match with or without their dashes.
    const digits = /^[\d\s+-]+$/.test(query) ? query.replace(/\D/g, "") : "";
    return row.getVisibleCells().some((cell) => {
      const value = String(cell.getValue() ?? "").toLowerCase();
      return value.includes(query) || (digits.length > 2 && value.replace(/-/g, "").includes(digits));
    });
  };

  const table = useReactTable({
    data,
    columns,
    state: { sorting, columnFilters, columnVisibility, globalFilter },
    onSortingChange: setSorting,
    onColumnFiltersChange: setColumnFilters,
    onColumnVisibilityChange: setColumnVisibility,
    onGlobalFilterChange: setGlobalFilter,
    globalFilterFn,
    defaultColumn: { filterFn: "arrIncludesSome" },
    getCoreRowModel: getCoreRowModel(),
    getFilteredRowModel: getFilteredRowModel(),
    getSortedRowModel: getSortedRowModel(),
    getPaginationRowModel: getPaginationRowModel(),
    initialState: { pagination: { pageSize: 10 } },
  });

  return (
    <div className="w-full space-y-3">
      <DataTableToolbar
        table={table}
        facetedFilters={facetedFilters}
        searchPlaceholder={searchPlaceholder}
        action={csv && <DataTableCsvButton table={table} csv={csv} />}
      />
      <div className="overflow-hidden rounded-xl border border-border/60 bg-card shadow-card">
        <Table>
          <TableHeader>
            {table.getHeaderGroups().map((headerGroup) => (
              <TableRow key={headerGroup.id}>
                {renderExpanded && <TableHead className="w-8"><span className="sr-only">Details</span></TableHead>}
                {headerGroup.headers.map((header) => (
                  <TableHead key={header.id}>
                    {header.isPlaceholder
                      ? null
                      : flexRender(header.column.columnDef.header, header.getContext())}
                  </TableHead>
                ))}
              </TableRow>
            ))}
          </TableHeader>
          <DataTableBody
            rows={table.getRowModel().rows}
            columns={columns}
            isLoading={isLoading}
            onRowClick={onRowClick}
            rowActions={rowActions}
            rowActionsLabel={rowActionsLabel}
            renderExpanded={renderExpanded}
          />
        </Table>
      </div>
      <DataTablePagination table={table} />
    </div>
  );
}
