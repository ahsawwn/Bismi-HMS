import { useMemo } from "react";
import type { ColumnDef } from "@tanstack/react-table";

import { usePdfEngines, usePdfTemplates } from "../hooks/usePdfTemplates";
import type { PdfTemplate } from "../schemas/pdfTemplateSchema";
import { DataTable } from "@/shared/components/data-table/DataTable";
import { Badge } from "@/shared/components/ui/badge";
import { Card, CardContent, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { PdfEngineSelect } from "./PdfEngineSelect";
import { PrintTemplateActions } from "./PrintTemplateActions";
import { PrintTemplatesIntro } from "./PrintTemplatesIntro";
import { HIDDEN_TEMPLATE_KINDS, paperLabel } from "./pdfTemplatePaper";

export function PrintTemplatesTab() {
  const templates = usePdfTemplates();
  const engines = usePdfEngines();
  const visible = useMemo(
    () =>
      (templates.data ?? []).filter(
        (template) => !HIDDEN_TEMPLATE_KINDS.includes(template.kind as (typeof HIDDEN_TEMPLATE_KINDS)[number]),
      ),
    [templates.data],
  );

  const columns = useMemo<ColumnDef<PdfTemplate>[]>(
    () => [
      {
        accessorKey: "name",
        header: "Template",
        cell: ({ row }) => (
          <div className="space-y-1">
            <div className="flex flex-wrap items-center gap-2">
              <span className="font-medium">{row.original.name}</span>
              <Badge variant={row.original.isBuiltin ? "secondary" : "default"}>
                {row.original.isBuiltin ? "Built-in" : "Customised"}
              </Badge>
            </div>
            <code className="text-xs text-muted-foreground">{row.original.kind}</code>
          </div>
        ),
      },
      {
        id: "paper",
        header: "Paper",
        cell: ({ row }) => (
          <span className="tabular text-xs">
            {paperLabel(row.original.paperWidthMm, row.original.paperHeightMm)}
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
      {
        accessorKey: "version",
        header: "Version",
        cell: ({ row }) => <span className="tabular text-xs">v{row.original.version}</span>,
      },
      {
        accessorKey: "updatedAt",
        header: "Updated",
        cell: ({ row }) => (
          <span className="tabular text-xs text-muted-foreground">
            {row.original.updatedAt.slice(0, 10)}
          </span>
        ),
      },
      {
        id: "actions",
        header: "Actions",
        cell: ({ row }) => <PrintTemplateActions template={row.original} />,
      },
    ],
    [],
  );

  return (
    <div className="space-y-4">
      <PrintTemplatesIntro
        total={visible.length}
        customised={visible.filter((template) => !template.isBuiltin).length}
        onPdfme={visible.filter((template) => engines.data?.[template.kind] === "pdfme").length}
      />
      <Card className="overflow-hidden shadow-sm">
        <CardHeader className="border-b bg-muted/25 py-3">
          <CardTitle className="text-base">A4 &amp; A5 document templates</CardTitle>
          <p className="text-xs text-muted-foreground">
            Edit the built-in layout, compare the sample, then switch only that kind to pdfme.
          </p>
        </CardHeader>
        <CardContent className="p-0">
          <DataTable
            columns={columns}
            data={visible}
            isLoading={templates.isPending}
            searchKey="name"
            searchPlaceholder="Search A4 and A5 templates…"
          />
        </CardContent>
      </Card>
    </div>
  );
}
