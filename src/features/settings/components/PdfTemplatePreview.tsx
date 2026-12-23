import { useEffect, useRef, useState } from "react";
import { TriangleAlert } from "lucide-react";
import { toast } from "sonner";
import type { Template } from "@pdfme/common";
import type { Viewer as ViewerInstance } from "@pdfme/ui";

import { EmptyState } from "@/shared/components/layout/EmptyState";
import { generatePdfBytes, pdfmePluginMap, preparePdf } from "@/shared/lib/pdf";

interface PdfTemplatePreviewProps {
  template: Template;
  inputs: Record<string, unknown>[];
  accent?: string;
}

/** pdfme Viewer inputs must be strings; a lab report is expanded into its pages. */
async function viewerState(template: Template, inputs: Record<string, unknown>[]) {
  const ready = await preparePdf(template, inputs[0] ?? {});
  const entries = Object.entries(ready.input).map(([key, value]) => [key, String(value)]);
  return { ...ready, inputs: [Object.fromEntries(entries) as Record<string, string>] };
}

function previewFailed() {
  toast.error("The preview could not be drawn. Check the template and its sample data.", {
    id: "pdf-preview",
  });
}

/**
 * In-app pdfme Viewer. The Designer writes a new template object on every edit,
 * so the instance is created once and updated imperatively to avoid flicker.
 *
 * Before touching the Viewer, a template is run through the real `generate()`
 * pipeline (`generatePdfBytes`) so a template referencing a missing font or an
 * otherwise invalid schema fails loudly, inline, instead of leaving a blank
 * panel or crashing the component tree.
 */
export default function PdfTemplatePreview({
  template,
  inputs,
  accent,
}: PdfTemplatePreviewProps) {
  const container = useRef<HTMLDivElement>(null);
  const viewer = useRef<ViewerInstance | null>(null);
  const latest = useRef({ template, inputs, accent });
  latest.current = { template, inputs, accent };
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    void (async () => {
      try {
        await generatePdfBytes(latest.current.template, latest.current.inputs[0] ?? {});
      } catch {
        if (active) setError("Preview failed — fix the template or try different sample data.");
        return;
      }
      const [{ Viewer }, schemas, state] = await Promise.all([
        import("@pdfme/ui"),
        import("@pdfme/schemas"),
        viewerState(latest.current.template, latest.current.inputs),
      ]);
      if (!active || !container.current) return;
      const { accent: currentAccent } = latest.current;
      viewer.current = new Viewer({
        domContainer: container.current,
        template: state.template,
        inputs: state.inputs,
        plugins: pdfmePluginMap(schemas),
        options: {
          font: state.font,
          ...(currentAccent && /^#[0-9a-f]{6}$/i.test(currentAccent)
            ? { theme: { token: { colorPrimary: currentAccent } } }
            : {}),
        },
      });
      if (active) setError(null);
    })().catch((err: unknown) => {
      previewFailed();
      if (active) {
        setError(
          err instanceof Error
            ? `Preview failed — ${err.message}`
            : "Preview failed — fix the template or try different sample data.",
        );
      }
    });
    return () => {
      active = false;
      viewer.current?.destroy();
      viewer.current = null;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  useEffect(() => {
    let active = true;
    void (async () => {
      try {
        await generatePdfBytes(template, inputs[0] ?? {});
      } catch {
        if (active) setError("Preview failed — fix the template or try different sample data.");
        return;
      }
      const state = await viewerState(template, inputs);
      if (!active) return;
      if (viewer.current) {
        viewer.current.updateTemplate(state.template);
        viewer.current.setInputs(state.inputs);
      } else if (container.current) {
        // The initial mount failed validation (so no Viewer exists yet); once
        // the template becomes valid, create it lazily instead of staying blank.
        const [{ Viewer }, schemas] = await Promise.all([
          import("@pdfme/ui"),
          import("@pdfme/schemas"),
        ]);
        if (!active || !container.current) return;
        const { accent: currentAccent } = latest.current;
        viewer.current = new Viewer({
          domContainer: container.current,
          template: state.template,
          inputs: state.inputs,
          plugins: pdfmePluginMap(schemas),
          options: {
            font: state.font,
            ...(currentAccent && /^#[0-9a-f]{6}$/i.test(currentAccent)
              ? { theme: { token: { colorPrimary: currentAccent } } }
              : {}),
          },
        });
      }
      setError(null);
    })().catch((err: unknown) => {
      previewFailed();
      if (active) {
        setError(
          err instanceof Error
            ? `Preview failed — ${err.message}`
            : "Preview failed — fix the template or try different sample data.",
        );
      }
    });
    return () => {
      active = false;
    };
  }, [template, inputs]);

  // The container div is always rendered (never swapped out for EmptyState)
  // so the Viewer instance in `viewer.current` is never left attached to a
  // detached node. On error we overlay the message on top of it instead of
  // unmounting it — the last good render stays visible underneath, and the
  // next successful template update can keep reusing the same live Viewer.
  return (
    <div className="relative h-full min-h-[70vh] w-full">
      <div
        ref={container}
        className="pdfme-viewer h-full min-h-[70vh] w-full overflow-hidden rounded-lg"
      />
      {error && (
        <div className="absolute inset-0 flex items-center justify-center rounded-lg bg-background/95">
          <EmptyState
            icon={TriangleAlert}
            title="Preview failed"
            description={error}
          />
        </div>
      )}
    </div>
  );
}
