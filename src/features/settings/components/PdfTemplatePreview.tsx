import { useEffect, useRef } from "react";
import { toast } from "sonner";
import type { Template } from "@pdfme/common";
import type { Viewer as ViewerInstance } from "@pdfme/ui";

import { pdfmePluginMap, preparePdf } from "@/shared/lib/pdf";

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

  useEffect(() => {
    let active = true;
    void (async () => {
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
    })().catch(previewFailed);
    return () => {
      active = false;
      viewer.current?.destroy();
      viewer.current = null;
    };
  }, []);

  useEffect(() => {
    let active = true;
    void viewerState(template, inputs)
      .then((state) => {
        if (!active) return;
        viewer.current?.updateTemplate(state.template);
        viewer.current?.setInputs(state.inputs);
      })
      .catch(previewFailed);
    return () => {
      active = false;
    };
  }, [template, inputs]);

  return (
    <div
      ref={container}
      className="pdfme-viewer h-full min-h-[70vh] w-full overflow-hidden rounded-lg"
    />
  );
}
