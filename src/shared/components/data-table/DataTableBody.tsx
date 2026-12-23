import { Fragment, useState, type ReactNode } from "react";
import { flexRender, type ColumnDef, type Row } from "@tanstack/react-table";
import { ChevronDown, ChevronRight, Search } from "lucide-react";

import { Button } from "@/shared/components/ui/button";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { TableBody, TableCell, TableRow } from "@/shared/components/ui/table";
import { RowContextMenu, type RowContextAction } from "@/shared/components/ui/row-context-menu";
import { cn } from "@/shared/lib/utils";

interface DataTableBodyProps<TData, TValue> {
  rows: Row<TData>[];
  columns: ColumnDef<TData, TValue>[];
  isLoading: boolean;
  onRowClick?: (row: TData) => void;
  rowActions?: (row: TData) => RowContextAction[];
  rowActionsLabel?: string;
  renderExpanded?: (row: TData) => ReactNode;
}

export function DataTableBody<TData, TValue>({
  rows,
  columns,
  isLoading,
  onRowClick,
  rowActions,
  rowActionsLabel,
  renderExpanded,
}: DataTableBodyProps<TData, TValue>) {
  const [open, setOpen] = useState<ReadonlySet<string>>(new Set());
  const width = columns.length + (renderExpanded ? 1 : 0);

  function toggle(id: string) {
    const next = new Set(open);
    if (!next.delete(id)) next.add(id);
    setOpen(next);
  }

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
          <TableCell colSpan={width} className="p-0">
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
      {rows.map((row, index) => {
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
            className={cn("hover:bg-muted", index % 2 === 1 && "bg-muted/40", onRowClick && "cursor-pointer")}
          >
            {renderExpanded && (
              <TableCell className="w-8 pr-0">
                <Button
                  type="button"
                  size="icon-sm"
                  variant="ghost"
                  aria-expanded={open.has(row.id)}
                  aria-label={open.has(row.id) ? "Hide details" : "Show details"}
                  onClick={(event) => {
                    event.stopPropagation();
                    toggle(row.id);
                  }}
                  onKeyDown={(event) => event.stopPropagation()}
                >
                  {open.has(row.id) ? <ChevronDown /> : <ChevronRight />}
                </Button>
              </TableCell>
            )}
            {row.getVisibleCells().map((cell) => (
              <TableCell key={cell.id}>
                {flexRender(cell.column.columnDef.cell, cell.getContext())}
              </TableCell>
            ))}
          </TableRow>
        );
        return (
          <Fragment key={row.id}>
            <RowContextMenu actions={actions} label={actions.length > 0 ? rowActionsLabel : undefined}>
              {tableRow}
            </RowContextMenu>
            {renderExpanded && open.has(row.id) && (
              <TableRow className="bg-muted/20 hover:bg-muted/20">
                <TableCell colSpan={width} className="p-4 whitespace-normal">
                  {renderExpanded(row.original)}
                </TableCell>
              </TableRow>
            )}
          </Fragment>
        );
      })}
    </TableBody>
  );
}
