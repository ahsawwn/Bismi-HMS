import { useState } from "react";
import {
  flexRender, getCoreRowModel, getFilteredRowModel, getPaginationRowModel,
  getSortedRowModel, useReactTable,
  type ColumnDef, type ColumnFiltersState, type FilterFn,
  type SortingState, type VisibilityState,
} from "@tanstack/react-table";

import { Table, TableHead, TableHeader, TableRow } from "@/shared/components/ui/table";
import { DataTableBody } from "@/shared/components/data-table/DataTableBody";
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
    return row
      .getVisibleCells()
      .some((cell) => String(cell.getValue() ?? "").toLowerCase().includes(query));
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
      />
      <div className="overflow-hidden rounded-lg border bg-card">
        <Table>
          <TableHeader>
            {table.getHeaderGroups().map((headerGroup) => (
              <TableRow key={headerGroup.id}>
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
          />
        </Table>
      </div>
      <DataTablePagination table={table} />
    </div>
  );
}
