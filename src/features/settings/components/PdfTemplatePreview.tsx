import { useEffect, useRef } from "react";
import type { Template } from "@pdfme/common";
import type { Viewer as ViewerInstance } from "@pdfme/ui";

import { normalizePdfInput, pdfmePluginMap } from "@/shared/lib/pdf";

interface PdfTemplatePreviewProps {
  template: Template;
  inputs: Record<string, unknown>[];
}

function viewerInputs(inputs: Record<string, unknown>[]): Record<string, string>[] {
  return inputs.map((input) =>
    Object.fromEntries(
      Object.entries(normalizePdfInput(input)).map(([key, value]) => [key, String(value)]),
    ),
  );
}

/**
 * In-app pdfme Viewer. The Designer writes a new template object on every edit,
 * so the instance is created once and updated imperatively to avoid flicker.
 */
export default function PdfTemplatePreview({
  template,
  inputs,
}: PdfTemplatePreviewProps) {
  const container = useRef<HTMLDivElement>(null);
  const viewer = useRef<ViewerInstance | null>(null);
  const latest = useRef({ template, inputs });
  latest.current = { template, inputs };

  useEffect(() => {
    let active = true;
    void (async () => {
      const [{ Viewer }, schemas] = await Promise.all([
        import("@pdfme/ui"),
        import("@pdfme/schemas"),
      ]);
      if (!active || !container.current) return;
      viewer.current = new Viewer({
        domContainer: container.current,
        template: latest.current.template,
        inputs: viewerInputs(latest.current.inputs),
        plugins: pdfmePluginMap(schemas),
      });
    })();
    return () => {
      active = false;
      viewer.current?.destroy();
      viewer.current = null;
    };
  }, []);

  useEffect(() => {
    viewer.current?.updateTemplate(template);
  }, [template]);

  useEffect(() => {
    viewer.current?.setInputs(viewerInputs(inputs));
  }, [inputs]);

  return <div ref={container} className="h-full min-h-[70vh] w-full" />;
}
