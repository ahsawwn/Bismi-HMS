import type { ColumnDef } from "@tanstack/react-table";
import { format } from "date-fns";
import { ExternalLink } from "lucide-react";

import { parseUtcStamp } from "@/features/attendance/lib/time";
import { DataTableColumnHeader } from "@/shared/components/data-table/DataTableColumnHeader";
import { Button } from "@/shared/components/ui/button";
import { formatBytes, kindIcon, kindLabel, refLabel } from "../lib/documentKinds";
import type { SavedDocument } from "../schemas/documentSchema";
import { DeleteDocumentButton } from "./DeleteDocumentButton";

/** "Lab order #38 · Visit #142": what the search box matches. */
export function referenceText(doc: SavedDocument): string {
  const ref = refLabel(doc.refTable, doc.refId);
  return doc.visitId !== null && doc.refTable !== "visit" ? `${ref} · Visit #${doc.visitId}` : ref;
}

export function documentColumns(
  onOpen: (doc: SavedDocument) => void,
  canDelete: boolean,
): ColumnDef<SavedDocument>[] {
  return [
    {
      id: "createdAt",
      accessorFn: (doc) => doc.createdAt,
      header: ({ column }) => <DataTableColumnHeader column={column} title="Date" />,
      cell: ({ row }) => (
        <span className="tabular">{format(parseUtcStamp(row.original.createdAt), "dd MMM yyyy, HH:mm")}</span>
      ),
    },
    {
      id: "kind",
      accessorFn: (doc) => doc.kind,
      header: ({ column }) => <DataTableColumnHeader column={column} title="Kind" />,
      cell: ({ row }) => {
        const Icon = kindIcon(row.original.kind);
        return (
          <span className="flex items-center gap-2">
            <Icon className="size-4 text-muted-foreground" />
            {kindLabel(row.original.kind)}
          </span>
        );
      },
    },
    {
      id: "ref",
      accessorFn: referenceText,
      header: ({ column }) => <DataTableColumnHeader column={column} title="Reference" />,
    },
    {
      id: "size",
      accessorFn: (doc) => doc.sizeBytes,
      header: ({ column }) => <DataTableColumnHeader column={column} title="Size" />,
      cell: ({ row }) => <span className="tabular">{formatBytes(row.original.sizeBytes)}</span>,
    },
    {
      id: "actions",
      header: () => <span className="sr-only">Actions</span>,
      cell: ({ row }) => (
        <div className="flex justify-end gap-1">
          <Button
            size="sm"
            variant="ghost"
            onClick={(event) => {
              event.stopPropagation();
              onOpen(row.original);
            }}
          >
            <ExternalLink /> Open
          </Button>
          {canDelete && <DeleteDocumentButton doc={row.original} />}
        </div>
      ),
    },
  ];
}
