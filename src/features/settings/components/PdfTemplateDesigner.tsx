import { useEffect, useRef } from "react";
import type { Template } from "@pdfme/common";
import type { Designer as DesignerInstance } from "@pdfme/ui";

/** Imperative pdfme wrapper. The heavy UI chunk is loaded only on this route. */
export default function PdfTemplateDesigner({
  template,
  onChange,
}: {
  template: Template;
  onChange: (template: Template) => void;
}) {
  const container = useRef<HTMLDivElement>(null);
  const designer = useRef<DesignerInstance | null>(null);
  const callback = useRef(onChange);
  callback.current = onChange;

  useEffect(() => {
    let active = true;
    void (async () => {
      const [{ Designer }, schemas] = await Promise.all([
        import("@pdfme/ui"),
        import("@pdfme/schemas"),
      ]);
      if (!active || !container.current) return;
      designer.current?.destroy();
      designer.current = new Designer({
        domContainer: container.current,
        template,
        plugins: {
          text: schemas.text,
          image: schemas.image,
          line: schemas.line,
          rectangle: schemas.rectangle,
        },
      });
      designer.current.onChangeTemplate((next) => callback.current(next as Template));
    })();
    return () => {
      active = false;
      designer.current?.destroy();
      designer.current = null;
    };
  }, [template]);

  return <div ref={container} className="h-full min-h-[70vh] w-full" />;
}
