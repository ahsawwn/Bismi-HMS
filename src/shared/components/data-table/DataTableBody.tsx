import { flexRender, type ColumnDef, type Row } from "@tanstack/react-table";
import { Search } from "lucide-react";

import { EmptyState } from "@/shared/components/layout/EmptyState";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { TableBody, TableCell, TableRow } from "@/shared/components/ui/table";
import { RowContextMenu, type RowContextAction } from "@/shared/components/ui/row-context-menu";

interface DataTableBodyProps<TData, TValue> {
  rows: Row<TData>[];
  columns: ColumnDef<TData, TValue>[];
  isLoading: boolean;
  onRowClick?: (row: TData) => void;
  rowActions?: (row: TData) => RowContextAction[];
  rowActionsLabel?: string;
}

export function DataTableBody<TData, TValue>({
  rows,
  columns,
  isLoading,
  onRowClick,
  rowActions,
  rowActionsLabel,
}: DataTableBodyProps<TData, TValue>) {
  if (isLoading) {
    return (
      <TableBody>
        {Array.from({ length: 5 }, (_, index) => (
          <TableRow key={index}>
            {columns.map((_, cellIndex) => (
              <TableCell key={cellIndex}><Skeleton className="h-4 w-full" /></TableCell>
            ))}
          </TableRow>
        ))}
      </TableBody>
    );
  }

  if (rows.length === 0) {
    return (
      <TableBody>
        <TableRow>
          <TableCell colSpan={columns.length} className="p-0">
            <EmptyState
              icon={Search}
              title="No results found."
              description="Try a different search or reset the filters."
              className="min-h-32 rounded-none border-none"
            />
          </TableCell>
        </TableRow>
      </TableBody>
    );
  }

  return (
    <TableBody>
      {rows.map((row) => {
        const actions = rowActions?.(row.original) ?? [];
        const tableRow = (
          <TableRow
            tabIndex={onRowClick ? 0 : undefined}
            onClick={() => onRowClick?.(row.original)}
            onKeyDown={(event) => {
              if (event.key === "Enter" || event.key === " ") {
                event.preventDefault();
                onRowClick?.(row.original);
              }
            }}
            className={onRowClick ? "cursor-pointer hover:bg-muted/30" : "hover:bg-muted/30"}
          >
            {row.getVisibleCells().map((cell) => (
              <TableCell key={cell.id}>
                {flexRender(cell.column.columnDef.cell, cell.getContext())}
              </TableCell>
            ))}
          </TableRow>
        );
        return actions.length > 0 ? (
          <RowContextMenu key={row.id} actions={actions} label={rowActionsLabel}>
            {tableRow}
          </RowContextMenu>
        ) : (
          <RowContextMenu key={row.id} actions={[]}>
            {tableRow}
          </RowContextMenu>
        );
      })}
    </TableBody>
  );
}
