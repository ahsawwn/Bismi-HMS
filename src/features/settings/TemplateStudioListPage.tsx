import { useMemo } from "react";
import type { ColumnDef } from "@tanstack/react-table";
import { RotateCcw } from "lucide-react";
import { toast } from "sonner";

import { usePdfEngines, useReloadBuiltinTemplates, useTemplates } from "./hooks/usePdfTemplates";
import { NewTemplateDialog } from "./components/NewTemplateDialog";
import { ImportTemplateDialog } from "./components/ImportTemplateDialog";
import { PdfEngineSelect } from "./components/PdfEngineSelect";
import { PrintTemplateActions } from "./components/PrintTemplateActions";
import { PrintTemplatesIntro } from "./components/PrintTemplatesIntro";
import { HIDDEN_TEMPLATE_KINDS, paperLabel } from "./components/pdfTemplatePaper";
import type { PdfTemplate } from "./schemas/pdfTemplateSchema";
import {
  AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent,
  AlertDialogDescription, AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
  AlertDialogTrigger,
} from "@/shared/components/ui/alert-dialog";
import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { DataTable } from "@/shared/components/data-table/DataTable";
import { PageContainer } from "@/shared/components/layout/PageContainer";
import { PageHeader } from "@/shared/components/layout/PageHeader";

const columns: ColumnDef<PdfTemplate>[] = [
  {
    accessorKey: "name",
    header: "Template",
    cell: ({ row }) => <span className="font-medium">{row.original.name}</span>,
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
    id: "badges",
    header: "Status",
    cell: ({ row }) => (
      <div className="flex flex-wrap gap-1.5">
        <Badge variant={row.original.isBuiltin ? "secondary" : "default"}>
          {row.original.isBuiltin ? "Built-in" : "Custom"}
        </Badge>
        {row.original.isActive && <Badge variant="outline">Active</Badge>}
      </div>
    ),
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
];

export default function TemplateStudioListPage() {
  const templates = useTemplates();
  const engines = usePdfEngines();
  const reload = useReloadBuiltinTemplates();

  const visible = useMemo(
    () =>
      (templates.data ?? []).filter(
        (template) => !HIDDEN_TEMPLATE_KINDS.includes(template.kind as (typeof HIDDEN_TEMPLATE_KINDS)[number]),
      ),
    [templates.data],
  );

  const groups = useMemo(() => {
    const byKind = new Map<string, PdfTemplate[]>();
    for (const template of visible) {
      const list = byKind.get(template.kind) ?? [];
      list.push(template);
      byKind.set(template.kind, list);
    }
    return Array.from(byKind.entries()).map(([kind, rows]) => {
      const label = rows.find((row) => row.isBuiltin)?.name ?? rows[0]?.name ?? kind;
      return { kind, label, rows };
    });
  }, [visible]);

  const actions = (
    <div className="flex flex-wrap items-center gap-2">
      <NewTemplateDialog />
      <ImportTemplateDialog />
      <AlertDialog>
        <AlertDialogTrigger asChild>
          <Button variant="outline" size="sm">
            <RotateCcw /> Reload built-in templates
          </Button>
        </AlertDialogTrigger>
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>Reload every built-in template?</AlertDialogTitle>
            <AlertDialogDescription>
              This resets every built-in template&apos;s content back to its shipped layout.
              Custom templates are never touched.
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel>Cancel</AlertDialogCancel>
            <AlertDialogAction
              variant="destructive"
              disabled={reload.isPending}
              onClick={() =>
                reload.mutate(undefined, {
                  onSuccess: (count) => toast.success(`${count} built-in template(s) reloaded`),
                  onError: (error) => toast.error(error.message),
                })
              }
            >
              Reload
            </AlertDialogAction>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
    </div>
  );

  return (
    <PageContainer max="wide">
      <PageHeader
        title="Template Studio"
        description="Design A4 and A5 PDFs with pdfme, keep multiple versions per kind, then activate the one you want live."
        action={actions}
      />
      <PrintTemplatesIntro
        total={visible.length}
        customised={visible.filter((template) => !template.isBuiltin).length}
        onPdfme={groups.filter((group) => engines.data?.[group.kind] === "pdfme").length}
      />
      <div className="space-y-4">
        {groups.map(({ kind, label, rows }) => (
          <Card key={kind} className="overflow-hidden shadow-sm">
            <CardHeader className="flex-row items-center justify-between gap-3 border-b bg-muted/25 py-3">
              <div>
                <CardTitle className="text-base">{label}</CardTitle>
                <p className="text-xs text-muted-foreground">
                  <code className="text-xs">{kind}</code>
                  {engines.data?.[kind] !== "pdfme" && (
                    <span className="ml-2 text-amber-600 dark:text-amber-500">
                      · on printpdf — Set Active has no visible effect until this kind uses pdfme
                    </span>
                  )}
                </p>
              </div>
              <div className="flex items-center gap-2">
                <span className="text-xs text-muted-foreground">Engine</span>
                <PdfEngineSelect kind={kind} name={label} />
              </div>
            </CardHeader>
            <CardContent className="p-0">
              <DataTable
                columns={columns}
                data={rows}
                isLoading={templates.isPending}
                searchKey="name"
                searchPlaceholder={`Search ${label} templates…`}
              />
            </CardContent>
          </Card>
        ))}
      </div>
    </PageContainer>
  );
}
