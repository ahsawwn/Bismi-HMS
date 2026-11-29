import { lazy, Suspense, useState } from "react";
import { FileText, Save } from "lucide-react";
import { useNavigate, useParams } from "react-router-dom";

import { usePdfTemplateDraft } from "./hooks/usePdfTemplateDraft";
import { useSettings } from "./hooks/useSettings";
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
  const { kind = "" } = useParams();
  const navigate = useNavigate();
  const editor = usePdfTemplateDraft(kind);
  const settings = useSettings();
  const [tab, setTab] = useState("design");
  const accent = settings.data?.["hospital.brand_color"];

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
    <div className="flex h-screen flex-col bg-background">
      <PdfTemplateEditorHeader
        kind={kind}
        name={editor.name}
        onNameChange={editor.setName}
        paper={editor.paper}
        onPaperChange={editor.setPaperSize}
        onPaperPreset={editor.applyPaperPreset}
        onDownload={() => void editor.downloadSample()}
        onSave={editor.persist}
        downloading={editor.downloading}
        saving={editor.saving}
        dirty={editor.dirty}
        canEdit={Boolean(draft)}
        accent={accent}
      />
      <main className="min-h-0 flex-1">
        {editor.query.isPending ? (
          skeleton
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
