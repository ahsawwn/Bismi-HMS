import { useEffect, useRef } from "react";
import type { Template, UIOptions } from "@pdfme/common";
import type { Designer as DesignerInstance } from "@pdfme/ui";

import { pdfmePluginMap } from "@/shared/lib/pdf";
import { loadPdfFonts } from "@/shared/lib/pdfFonts";

interface Props {
  template: Template;
  onChange: (template: Template) => void;
  accent?: string;
}

function designerOptions(accent?: string): UIOptions {
  const options: UIOptions = {
    lang: "en",
    sidebarOpen: true,
    leftSidebarWidth: 248,
    rightSidebarWidth: 296,
    zoomLevel: 1,
    maxZoom: 3,
    requiredByDefault: false,
  };
  if (accent && /^#[0-9a-f]{6}$/i.test(accent)) {
    options.theme = {
      token: {
        colorPrimary: accent,
        borderRadius: 8,
        controlHeight: 32,
      },
      components: {
        Button: { fontWeight: 500 },
        Tabs: { horizontalItemGutter: 16 },
      },
    };
  }
  return options;
}

/**
 * Imperative pdfme wrapper. The instance is created once per mount; host changes
 * (paper size/preset) call updateTemplate while editor edits keep their history.
 */
export default function PdfTemplateDesigner({ template, onChange, accent }: Props) {
  const container = useRef<HTMLDivElement>(null);
  const designer = useRef<DesignerInstance | null>(null);
  const latestTemplate = useRef(template);
  const latestAccent = useRef(accent);
  const lastEmitted = useRef(JSON.stringify(template));
  const callback = useRef(onChange);
  latestTemplate.current = template;
  latestAccent.current = accent;
  callback.current = onChange;

  useEffect(() => {
    let active = true;
    void (async () => {
      const [{ Designer }, schemas, font] = await Promise.all([
        import("@pdfme/ui"),
        import("@pdfme/schemas"),
        loadPdfFonts(),
      ]);
      if (!active || !container.current) return;
      designer.current?.destroy();
      designer.current = new Designer({
        domContainer: container.current,
        template: latestTemplate.current,
        plugins: pdfmePluginMap(schemas),
        options: { ...designerOptions(latestAccent.current), font },
      });
      designer.current.onChangeTemplate((next) => {
        lastEmitted.current = JSON.stringify(next);
        callback.current(next as Template);
      });
    })();
    return () => {
      active = false;
      designer.current?.destroy();
      designer.current = null;
    };
  }, []);

  useEffect(() => {
    const serialized = JSON.stringify(template);
    if (serialized === lastEmitted.current) return;
    lastEmitted.current = serialized;
    designer.current?.updateTemplate(template);
  }, [template]);

  useEffect(() => {
    designer.current?.updateOptions(designerOptions(accent));
  }, [accent]);

  return (
    <div className="h-full min-h-[70vh] w-full overflow-hidden rounded-xl border bg-card shadow-sm">
      <div ref={container} className="pdfme-designer h-full min-h-[70vh] w-full" />
    </div>
  );
}
