import { lazy, Suspense, useEffect, useMemo, useState } from "react";
import { Save } from "lucide-react";
import { useParams } from "react-router-dom";
import { toast } from "sonner";
import type { Template } from "@pdfme/common";

import { usePdfTemplate, useSavePdfTemplate } from "./hooks/usePdfTemplates";
import { PdfTemplateEditorHeader } from "./components/PdfTemplateEditorHeader";
import PdfTemplatePreview from "./components/PdfTemplatePreview";
import { PdfTemplateSamplePanel } from "./components/PdfTemplateSamplePanel";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/shared/components/ui/tabs";
import { generatePdfBytes, normalizePdfInput, previewPdfBytes } from "@/shared/lib/pdf";
const Designer = lazy(() => import("./components/PdfTemplateDesigner"));

export default function PdfTemplateEditorPage() {
  const { kind = "" } = useParams();
  const template = usePdfTemplate(kind);
  const save = useSavePdfTemplate(kind);
  const [draft, setDraft] = useState<Template | null>(null);
  const [name, setName] = useState("");
  const [paper, setPaper] = useState({ width: 210, height: 297 });
  const [sample, setSample] = useState<Record<string, unknown>>({});
  const [builtinSample, setBuiltinSample] = useState<Record<string, unknown>>({});
  const [tab, setTab] = useState("design");
  const [downloading, setDownloading] = useState(false);

  useEffect(() => {
    if (!template.data) return;
    setName(template.data.name);
    setPaper({ width: template.data.paperWidthMm, height: template.data.paperHeightMm });
    let parsed: Template;
    try {
      parsed = JSON.parse(template.data.templateJson) as Template;
    } catch {
      toast.error("This template is not valid JSON");
      return;
    }
    setDraft(parsed);
    const samples = (parsed.sampledata ?? []) as Record<string, unknown>[];
    const first = samples[0] ?? {};
    setSample(first);
    setBuiltinSample(first);
  }, [template.data]);

  const fields = useMemo(() => draft?.schemas.flat().map((schema) => schema.name) ?? [], [draft]);
  const inputs = useMemo(() => [normalizePdfInput(sample)], [sample]);

  function updateSample(next: Record<string, unknown>) {
    setSample(next);
    setDraft((current) => (current ? { ...current, sampledata: [next] } : current));
  }

  function setPaperSize(axis: "width" | "height", value: number) {
    if (!Number.isFinite(value) || value <= 0) return;
    setPaper((current) => ({ ...current, [axis]: value }));
    setDraft((current) =>
      current && typeof current.basePdf === "object" && "width" in current.basePdf
        ? { ...current, basePdf: { ...current.basePdf, [axis]: value } }
        : current,
    );
  }

  async function downloadSample() {
    if (!draft) return;
    setDownloading(true);
    try {
      const bytes = await generatePdfBytes(draft, sample);
      await previewPdfBytes(bytes, `${kind}-sample.pdf`);
      toast.success("Sample PDF downloaded");
    } catch {
      toast.error("Could not generate the sample PDF");
    } finally {
      setDownloading(false);
    }
  }

  function persist() {
    if (!draft || !name.trim()) return;
    save.mutate(
      {
        name: name.trim(),
        paperWidthMm: paper.width,
        paperHeightMm: paper.height,
        templateJson: JSON.stringify(draft),
      },
      {
        onSuccess: () => toast.success("Template saved"),
        onError: (error) => toast.error(error.message),
      },
    );
  }

  const skeleton = <Skeleton className="m-4 h-[70vh] w-[calc(100%-2rem)]" />;

  return (
    <div className="flex h-screen flex-col bg-background">
      <PdfTemplateEditorHeader
        kind={kind}
        name={name}
        onNameChange={setName}
        paper={paper}
        onPaperChange={setPaperSize}
        onDownload={() => void downloadSample()}
        onSave={persist}
        downloading={downloading}
        saving={save.isPending}
        canEdit={Boolean(draft)}
      />
      <main className="min-h-0 flex-1">
        {template.isPending ? (
          skeleton
        ) : template.isError || !draft ? (
          <EmptyState
            icon={Save}
            title="Template unavailable"
            description={template.error?.message ?? "This template could not be loaded."}
          />
        ) : (
          <Tabs value={tab} onValueChange={setTab} className="flex h-full min-h-0 flex-col">
            <TabsList className="m-3 mb-0 self-start">
              <TabsTrigger value="design">Designer</TabsTrigger>
              <TabsTrigger value="preview">Sample preview</TabsTrigger>
            </TabsList>
            <TabsContent value="design" className="min-h-0 flex-1">
              <Suspense fallback={skeleton}>
                <Designer template={draft} onChange={setDraft} />
              </Suspense>
            </TabsContent>
            <TabsContent value="preview" className="min-h-0 flex-1 overflow-auto">
              <div className="grid gap-4 p-4 lg:grid-cols-[minmax(280px,360px)_minmax(0,1fr)]">
                <PdfTemplateSamplePanel
                  sample={sample}
                  fields={fields}
                  onChange={updateSample}
                  onReset={() => updateSample(builtinSample)}
                />
                <div className="min-h-[70vh] rounded-xl border bg-muted/30 p-2">
                  <Suspense fallback={skeleton}>
                    <PdfTemplatePreview template={draft} inputs={inputs} />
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
