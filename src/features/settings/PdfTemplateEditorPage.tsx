import { lazy, Suspense, useState } from "react";
import { FileText, Save, TriangleAlert } from "lucide-react";
import { useNavigate, useParams } from "react-router-dom";
import { toast } from "sonner";

import { usePdfTemplateDraft } from "./hooks/usePdfTemplateDraft";
import { useSettings } from "./hooks/useSettings";
import { useDeleteTemplate } from "./hooks/usePdfTemplates";
import { PdfTemplateEditorHeader } from "./components/PdfTemplateEditorHeader";
import { PdfTemplateSamplePanel } from "./components/PdfTemplateSamplePanel";
import PdfTemplatePreview from "./components/PdfTemplatePreview";
import { HIDDEN_TEMPLATE_KINDS } from "./components/pdfTemplatePaper";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { Button } from "@/shared/components/ui/button";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/shared/components/ui/tabs";

const Designer = lazy(() => import("./components/PdfTemplateDesigner"));

export default function PdfTemplateEditorPage() {
  const { id = "" } = useParams<{ id: string }>();
  const templateId = Number(id);
  const navigate = useNavigate();
  const editor = usePdfTemplateDraft(templateId);
  const settings = useSettings();
  const deleteTemplate = useDeleteTemplate();
  const [tab, setTab] = useState("design");
  const accent = settings.data?.["hospital.brand_color"];
  const record = editor.query.data;
  const kind = record?.kind ?? "";

  if (HIDDEN_TEMPLATE_KINDS.includes(kind as (typeof HIDDEN_TEMPLATE_KINDS)[number])) {
    return (
      <EmptyState
        icon={FileText}
        title="Managed in Printing"
        description="Thermal receipts are configured with the raw ESC/POS layout, not the PDF designer."
        action={
          <Button onClick={() => navigate("/settings/printing")}>
            Open receipt settings
          </Button>
        }
      />
    );
  }

  const skeleton = <Skeleton className="m-4 h-[70vh] w-[calc(100%-2rem)]" />;
  const draft = editor.draft;

  return (
    <div className="flex h-screen flex-col bg-background md:h-[calc(100dvh-13.75rem)] short:h-[calc(100dvh-11rem)] md:min-h-[32rem]">
      <PdfTemplateEditorHeader
        kind={kind}
        name={editor.name}
        onNameChange={editor.setName}
        paper={editor.paper}
        onPaperChange={editor.setPaperSize}
        onPaperPreset={editor.applyPaperPreset}
        widthWarning={editor.widthWarning}
        onDownload={() => void editor.downloadSample()}
        onSave={editor.persist}
        onSaveAs={editor.saveAs}
        onActivate={editor.activate}
        onReset={editor.resetToBuiltin}
        onClose={() => navigate("/settings/templates")}
        isActive={record?.isActive ?? false}
        isBuiltin={record?.isBuiltin ?? false}
        downloading={editor.downloading}
        saving={editor.saving}
        savingAs={editor.savingAs}
        activating={editor.activating}
        resetting={editor.resetting}
        dirty={editor.dirty}
        canEdit={Boolean(draft)}
        accent={accent}
      />
      <main className="min-h-0 flex-1">
        {editor.query.isPending ? (
          skeleton
        ) : editor.invalid ? (
          <EmptyState
            icon={TriangleAlert}
            title="This template is invalid — fix or reset"
            description="The saved template JSON is missing a basePdf or has no schema pages, so it cannot be opened in the designer."
            action={
              record?.isBuiltin ? (
                <Button onClick={editor.resetToBuiltin} disabled={editor.resetting}>
                  Reset to built-in
                </Button>
              ) : (
                <Button
                  variant="destructive"
                  disabled={deleteTemplate.isPending}
                  onClick={() =>
                    deleteTemplate.mutate(templateId, {
                      onSuccess: () => {
                        toast.success("Template deleted");
                        navigate("/settings/templates");
                      },
                      onError: (error) => toast.error(error.message),
                    })
                  }
                >
                  Delete
                </Button>
              )
            }
          />
        ) : editor.query.isError || !draft ? (
          <EmptyState
            icon={Save}
            title="Template unavailable"
            description={
              editor.query.error?.message ?? "This template could not be loaded."
            }
          />
        ) : (
          <Tabs value={tab} onValueChange={setTab} className="flex h-full min-h-0 flex-col">
            <TabsList className="m-3 mb-0 self-start">
              <TabsTrigger value="design">Designer</TabsTrigger>
              <TabsTrigger value="preview">Sample preview</TabsTrigger>
            </TabsList>
            <TabsContent value="design" className="min-h-0 flex-1 p-3 pt-2">
              <Suspense fallback={skeleton}>
                <Designer
                  template={draft}
                  onChange={editor.setDraft}
                  accent={accent}
                />
              </Suspense>
            </TabsContent>
            <TabsContent value="preview" className="min-h-0 flex-1 overflow-auto">
              <div className="grid gap-4 p-4 lg:grid-cols-[minmax(280px,360px)_minmax(0,1fr)]">
                <PdfTemplateSamplePanel
                  sample={editor.sample}
                  fields={editor.fields}
                  onChange={editor.updateSample}
                  onReset={() => editor.updateSample(editor.builtinSample)}
                />
                <div className="min-h-[70vh] rounded-xl border bg-muted/30 p-2 shadow-sm">
                  <Suspense fallback={skeleton}>
                    <PdfTemplatePreview
                      template={draft}
                      inputs={editor.inputs}
                      accent={accent}
                    />
                  </Suspense>
                </div>
              </div>
            </TabsContent>
          </Tabs>
        )}
      </main>
    </div>
  );
}
