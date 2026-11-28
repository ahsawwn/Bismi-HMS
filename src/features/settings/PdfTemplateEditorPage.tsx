import { lazy, Suspense, useEffect, useState } from "react";
import { ArrowLeft, Eye, Save } from "lucide-react";
import { useNavigate, useParams } from "react-router-dom";
import { toast } from "sonner";
import type { Template } from "@pdfme/common";

import { usePdfTemplate, useSavePdfTemplate } from "./hooks/usePdfTemplates";
import { Button } from "@/shared/components/ui/button";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { Input } from "@/shared/components/ui/input";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { generatePdfBytes, previewPdfBytes } from "@/shared/lib/pdf";

const Designer = lazy(() => import("./components/PdfTemplateDesigner"));

export default function PdfTemplateEditorPage() {
  const { kind = "" } = useParams();
  const navigate = useNavigate();
  const template = usePdfTemplate(kind);
  const save = useSavePdfTemplate(kind);
  const [draft, setDraft] = useState<Template | null>(null);
  const [name, setName] = useState("");

  useEffect(() => {
    if (!template.data) return;
    setName(template.data.name);
    try {
      setDraft(JSON.parse(template.data.templateJson) as Template);
    } catch {
      toast.error("This template is not valid JSON");
    }
  }, [template.data]);

  async function preview() {
    if (!draft) return;
    const samples = (draft.sampledata ?? []) as Record<string, unknown>[];
    const sample = samples[0] ?? {};
    const bytes = await generatePdfBytes(draft, sample);
    await previewPdfBytes(bytes, `${kind}-preview.pdf`);
  }

  function persist() {
    if (!draft || !name.trim()) return;
    save.mutate(
      {
        name: name.trim(),
        paperWidthMm: template.data?.paperWidthMm ?? 210,
        paperHeightMm: template.data?.paperHeightMm ?? 297,
        templateJson: JSON.stringify(draft),
      },
      {
        onSuccess: () => toast.success("Template saved"),
        onError: (error) => toast.error(error.message),
      },
    );
  }

  return (
    <div className="flex h-screen flex-col bg-background">
      <header className="sticky top-0 z-20 flex flex-wrap items-center gap-3 border-b bg-card px-4 py-3">
        <Button variant="ghost" size="sm" onClick={() => navigate("/settings")}>
          <ArrowLeft /> Back
        </Button>
        <div className="min-w-48 flex-1">
          <p className="text-xs text-muted-foreground">{kind}</p>
          <Input
            aria-label="Template name"
            value={name}
            onChange={(event) => setName(event.target.value)}
            className="h-8"
          />
        </div>
        <Button variant="outline" size="sm" onClick={() => void preview()} disabled={!draft}>
          <Eye /> Preview with sample data
        </Button>
        <Button size="sm" onClick={persist} disabled={!draft || save.isPending}>
          <Save /> Save
        </Button>
      </header>
      <main className="min-h-0 flex-1">
        {template.isPending ? (
          <Skeleton className="m-4 h-[80vh] w-[calc(100%-2rem)]" />
        ) : template.isError || !draft ? (
          <EmptyState
            icon={Save}
            title="Template unavailable"
            description={template.error?.message ?? "This template could not be loaded."}
          />
        ) : (
          <Suspense fallback={<Skeleton className="m-4 h-[80vh] w-[calc(100%-2rem)]" />}>
            <Designer template={draft} onChange={setDraft} />
          </Suspense>
        )}
      </main>
    </div>
  );
}
