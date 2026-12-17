import { useEffect, useMemo, useState } from "react";
import { useNavigate } from "react-router-dom";
import { toast } from "sonner";
import type { Template } from "@pdfme/common";

import {
  useCreateTemplate,
  useResetTemplateToBuiltin,
  useSetActiveTemplate,
  useTemplate,
  useUpdateTemplate,
} from "./usePdfTemplates";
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

/**
 * Guards against handing the pdfme Designer something it cannot open. A
 * template row whose `templateJson` is syntactically valid JSON but not a
 * pdfme `Template` (missing `basePdf`, no schema pages) would otherwise
 * crash the designer/generator deep inside pdfme internals.
 */
export function isDesignerSafeTemplate(value: unknown): value is Template {
  if (typeof value !== "object" || value === null) return false;
  const candidate = value as Record<string, unknown>;
  return (
    "basePdf" in candidate &&
    Array.isArray(candidate.schemas) &&
    candidate.schemas.length > 0
  );
}

/** Local, unsaved editor state for one pdfme template row, by id. */
export function usePdfTemplateDraft(id: number) {
  const navigate = useNavigate();
  const query = useTemplate(id);
  const update = useUpdateTemplate();
  const create = useCreateTemplate();
  const setActive = useSetActiveTemplate();
  const resetBuiltin = useResetTemplateToBuiltin();

  const [draft, setDraft] = useState<Template | null>(null);
  const [name, setName] = useState("");
  const [paper, setPaper] = useState<Paper>(PAPER_PRESETS.a4);
  const [sample, setSample] = useState<Record<string, unknown>>({});
  const [builtinSample, setBuiltinSample] = useState<Record<string, unknown>>({});
  const [snapshot, setSnapshot] = useState<Snapshot | null>(null);
  const [downloading, setDownloading] = useState(false);
  const [invalid, setInvalid] = useState(false);

  useEffect(() => {
    const record = query.data;
    if (!record) return;
    const nextPaper = {
      width: record.paperWidthMm,
      height: record.paperHeightMm,
    };
    setName(record.name);
    setPaper(nextPaper);

    let parsed: unknown;
    try {
      parsed = JSON.parse(record.templateJson);
    } catch {
      toast.error("This template is not valid JSON");
      setInvalid(true);
      setDraft(null);
      return;
    }
    if (!isDesignerSafeTemplate(parsed)) {
      toast.error("This template is missing a basePdf or has no schema pages");
      setInvalid(true);
      setDraft(null);
      return;
    }
    setInvalid(false);
    const first = ((parsed.sampledata ?? []) as Record<string, unknown>[])[0] ?? {};
    setDraft(parsed);
    setSample(first);
    setBuiltinSample(first);
    setSnapshot({
      name: record.name,
      paper: nextPaper,
      json: JSON.stringify(parsed),
    });
    // eslint-disable-next-line react-hooks/exhaustive-deps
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

  /** True once an edit changes an 80mm-kind template's width away from its loaded value. */
  const widthWarning =
    query.data?.paperWidthMm === 80 && paper.width !== query.data.paperWidthMm;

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
      await previewPdfBytes(bytes, `${query.data?.kind ?? "template"}-sample.pdf`);
      toast.success("Sample PDF downloaded");
    } catch {
      toast.error("Could not generate the sample PDF");
    } finally {
      setDownloading(false);
    }
  }

  function persist() {
    if (!draft || !name.trim()) return;
    update.mutate(
      {
        id,
        input: {
          name: name.trim(),
          paperWidthMm: paper.width,
          paperHeightMm: paper.height,
          templateJson: JSON.stringify(draft),
        },
      },
      {
        onSuccess: () => toast.success("Template saved"),
        onError: (error) => toast.error(error.message),
      },
    );
  }

  function saveAs(newName: string) {
    const trimmed = newName.trim();
    if (!trimmed || !draft || !query.data) return;
    create.mutate(
      {
        kind: query.data.kind,
        name: trimmed,
        paperWidthMm: paper.width,
        paperHeightMm: paper.height,
        templateJson: JSON.stringify(draft),
      },
      {
        onSuccess: (created) => {
          toast.success("Template saved as a new copy");
          navigate(`/settings/templates/${created.id}`);
        },
        onError: (error) => toast.error(error.message),
      },
    );
  }

  function activate() {
    setActive.mutate(id, {
      onSuccess: () => toast.success(`${name || "Template"} is now active`),
      onError: (error) => toast.error(error.message),
    });
  }

  function resetToBuiltin() {
    resetBuiltin.mutate(id, {
      onSuccess: () => toast.success("Template reset to built-in"),
      onError: (error) => toast.error(error.message),
    });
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
    invalid,
    widthWarning,
    downloading,
    saving: update.isPending,
    savingAs: create.isPending,
    activating: setActive.isPending,
    resetting: resetBuiltin.isPending,
    updateSample,
    setPaperSize,
    applyPaperPreset,
    downloadSample,
    persist,
    saveAs,
    activate,
    resetToBuiltin,
  };
}
