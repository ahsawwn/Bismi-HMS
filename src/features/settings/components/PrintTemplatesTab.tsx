import { useMemo } from "react";
import { Copy, Pencil, RotateCcw } from "lucide-react";
import { useNavigate } from "react-router-dom";
import { toast } from "sonner";
import type { ColumnDef } from "@tanstack/react-table";

import { usePdfTemplates, useResetPdfTemplate } from "../hooks/usePdfTemplates";
import { PdfEngineSelect } from "./PdfEngineSelect";
import type { PdfTemplate } from "../schemas/pdfTemplateSchema";
import { DataTable } from "@/shared/components/data-table/DataTable";
import {
  AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent,
  AlertDialogDescription, AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
  AlertDialogTrigger,
} from "@/shared/components/ui/alert-dialog";
import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";

function downloadCopy(template: PdfTemplate): void {
  const blob = new Blob([template.templateJson], { type: "application/json" });
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = `${template.kind}-copy.json`;
  anchor.click();
  window.setTimeout(() => URL.revokeObjectURL(url), 30_000);
  toast.success("Template JSON downloaded");
}

export function PrintTemplatesTab() {
  const templates = usePdfTemplates();
  const reset = useResetPdfTemplate();
  const navigate = useNavigate();

  const columns = useMemo<ColumnDef<PdfTemplate>[]>(
    () => [
      {
        accessorKey: "name",
        header: "Name",
        cell: ({ row }) => (
          <div className="flex items-center gap-2">
            <span className="font-medium">{row.original.name}</span>
            {row.original.isBuiltin && <Badge variant="secondary">Built-in</Badge>}
          </div>
        ),
      },
      { accessorKey: "kind", header: "Kind", cell: ({ row }) => <code className="text-xs">{row.original.kind}</code> },
      {
        id: "paper",
        header: "Paper",
        cell: ({ row }) => (
          <span className="tabular text-xs">
            {row.original.paperWidthMm} × {row.original.paperHeightMm} mm
          </span>
        ),
      },
      {
        id: "engine",
        header: "Engine",
        cell: ({ row }) => (
          <PdfEngineSelect kind={row.original.kind} name={row.original.name} />
        ),
      },
      { accessorKey: "version", header: "Version", cell: ({ row }) => <span className="tabular">{row.original.version}</span> },
      {
        id: "actions",
        header: "Actions",
        cell: ({ row }) => (
          <div className="flex justify-end gap-1">
            <Button
              variant="ghost"
              size="icon"
              aria-label={`Edit ${row.original.name}`}
              onClick={() => navigate(`/settings/templates/${row.original.kind}/edit`)}
            >
              <Pencil />
            </Button>
            <Button
              variant="ghost"
              size="icon"
              aria-label={`Duplicate ${row.original.name}`}
              onClick={() => downloadCopy(row.original)}
            >
              <Copy />
            </Button>
            <AlertDialog>
              <AlertDialogTrigger asChild>
                <Button variant="ghost" size="icon" aria-label={`Reset ${row.original.name}`}>
                  <RotateCcw />
                </Button>
              </AlertDialogTrigger>
              <AlertDialogContent>
                <AlertDialogHeader>
                  <AlertDialogTitle>Reset this template?</AlertDialogTitle>
                  <AlertDialogDescription>
                    Your edits to {row.original.name} will be discarded and the built-in layout restored.
                  </AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                  <AlertDialogCancel>Cancel</AlertDialogCancel>
                  <AlertDialogAction
                    disabled={reset.isPending}
                    onClick={() =>
                      reset.mutate(row.original.kind, {
                        onSuccess: () => toast.success("Template reset to built-in"),
                        onError: (error) => toast.error(error.message),
                      })
                    }
                  >
                    Reset
                  </AlertDialogAction>
                </AlertDialogFooter>
              </AlertDialogContent>
            </AlertDialog>
          </div>
        ),
      },
    ],
    [navigate, reset],
  );

  return (
    <DataTable
      columns={columns}
      data={templates.data ?? []}
      isLoading={templates.isPending}
      searchKey="name"
      searchPlaceholder="Search templates…"
    />
  );
}
