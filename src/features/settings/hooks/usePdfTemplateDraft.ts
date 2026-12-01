import { useEffect, useMemo, useState } from "react";
import { toast } from "sonner";
import type { Template } from "@pdfme/common";

import { usePdfTemplate, useSavePdfTemplate } from "./usePdfTemplates";
import {
  PAPER_PRESETS,
  withPaperSize,
  type PaperPreset,
} from "../components/pdfTemplatePaper";
import {
  generatePdfBytes,
  normalizePdfInput,
  previewPdfBytes,
} from "@/shared/lib/pdf";

type Paper = { width: number; height: number };
type Snapshot = { name: string; paper: Paper; json: string };

/** Local, unsaved editor state for one pdfme template. */
export function usePdfTemplateDraft(kind: string) {
  const query = usePdfTemplate(kind);
  const save = useSavePdfTemplate(kind);
  const [draft, setDraft] = useState<Template | null>(null);
  const [name, setName] = useState("");
  const [paper, setPaper] = useState<Paper>(PAPER_PRESETS.a4);
  const [sample, setSample] = useState<Record<string, unknown>>({});
  const [builtinSample, setBuiltinSample] = useState<Record<string, unknown>>({});
  const [snapshot, setSnapshot] = useState<Snapshot | null>(null);
  const [downloading, setDownloading] = useState(false);

  useEffect(() => {
    const record = query.data;
    if (!record) return;
    let parsed: Template;
    try {
      parsed = JSON.parse(record.templateJson) as Template;
    } catch {
      toast.error("This template is not valid JSON");
      return;
    }
    const nextPaper = {
      width: record.paperWidthMm,
      height: record.paperHeightMm,
    };
    const first = ((parsed.sampledata ?? []) as Record<string, unknown>[])[0] ?? {};
    setName(record.name);
    setPaper(nextPaper);
    setDraft(parsed);
    setSample(first);
    setBuiltinSample(first);
    setSnapshot({
      name: record.name,
      paper: nextPaper,
      json: JSON.stringify(parsed),
    });
  }, [query.data]);

  const fields = useMemo(
    () => draft?.schemas.flat().flatMap((s) => (s.readOnly ? [] : [s.name])) ?? [],
    [draft],
  );
  const inputs = useMemo(() => [normalizePdfInput(sample)], [sample]);
  const dirty = snapshot
    ? name !== snapshot.name ||
      paper.width !== snapshot.paper.width ||
      paper.height !== snapshot.paper.height ||
      (draft !== null && JSON.stringify(draft) !== snapshot.json)
    : false;

  function updateSample(next: Record<string, unknown>) {
    setSample(next);
    setDraft((current) => (current ? { ...current, sampledata: [next] } : current));
  }

  function setPaperSize(axis: keyof Paper, value: number) {
    if (!Number.isFinite(value) || value <= 0) return;
    const next = { ...paper, [axis]: value };
    setPaper(next);
    setDraft((current) => (current ? withPaperSize(current, next) : current));
  }

  function applyPaperPreset(preset: PaperPreset) {
    const next = PAPER_PRESETS[preset];
    setPaper(next);
    setDraft((current) => (current ? withPaperSize(current, next) : current));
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

  return {
    query,
    draft,
    setDraft,
    name,
    setName,
    paper,
    fields,
    inputs,
    sample,
    builtinSample,
    dirty,
    downloading,
    saving: save.isPending,
    updateSample,
    setPaperSize,
    applyPaperPreset,
    downloadSample,
    persist,
  };
}
