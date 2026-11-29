import { useEffect, useMemo, useState } from "react";
import { Check, RotateCcw } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Input } from "@/shared/components/ui/input";
import { Textarea } from "@/shared/components/ui/textarea";

interface PdfTemplateSamplePanelProps {
  sample: Record<string, unknown>;
  fields: string[];
  onChange: (sample: Record<string, unknown>) => void;
  onReset: () => void;
}

/** Editable JSON sample whose values feed the live pdfme preview. */
export function PdfTemplateSamplePanel({
  sample,
  fields,
  onChange,
  onReset,
}: PdfTemplateSamplePanelProps) {
  const [text, setText] = useState(() => JSON.stringify(sample, null, 2));

  useEffect(() => {
    setText(JSON.stringify(sample, null, 2));
  }, [sample]);

  const invalid = useMemo(() => {
    try {
      const parsed: unknown = JSON.parse(text);
      return parsed === null || typeof parsed !== "object" || Array.isArray(parsed);
    } catch {
      return true;
    }
  }, [text]);

  function apply() {
    try {
      const parsed: unknown = JSON.parse(text);
      if (parsed === null || typeof parsed !== "object" || Array.isArray(parsed)) {
        throw new Error("Expected a JSON object");
      }
      onChange(parsed as Record<string, unknown>);
      toast.success("Sample data applied to the preview");
    } catch {
      toast.error("Sample data must be a valid JSON object");
    }
  }

  function setValue(key: string, value: string) {
    onChange({ ...sample, [key]: value });
  }

  return (
    <Card className="min-h-0">
      <CardHeader className="pb-2">
        <CardTitle className="text-base">Sample data</CardTitle>
        <p className="text-xs text-muted-foreground">
          These values fill the template fields in the preview and in the downloaded sample PDF.
          They are stored with the template for future verification.
        </p>
      </CardHeader>
      <CardContent className="space-y-3">
        {fields.length > 0 && (
          <div className="space-y-2">
            <p className="text-xs font-medium text-muted-foreground">Fields</p>
            {fields.map((field) => (
              <div key={field} className="grid grid-cols-[minmax(0,9rem)_1fr] items-center gap-2">
                <code className="truncate text-xs">{field}</code>
                <Input
                  aria-label={`Sample ${field}`}
                  value={String(sample[field] ?? "")}
                  onChange={(event) => setValue(field, event.target.value)}
                  className="h-8"
                />
              </div>
            ))}
          </div>
        )}
        <div className="space-y-1.5">
          <label htmlFor="sample-json" className="text-xs font-medium text-muted-foreground">
            Or edit all values as JSON
          </label>
          <Textarea
            id="sample-json"
            value={text}
            onChange={(event) => setText(event.target.value)}
            rows={12}
            spellCheck={false}
            className="font-mono text-xs"
            aria-invalid={invalid}
          />
          {invalid && <p className="text-sm text-destructive">Enter a valid JSON object.</p>}
        </div>
        <div className="flex flex-wrap gap-2">
          <Button size="sm" onClick={apply} disabled={invalid}>
            <Check /> Apply JSON
          </Button>
          <Button size="sm" variant="outline" onClick={onReset}>
            <RotateCcw /> Restore built-in sample
          </Button>
        </div>
      </CardContent>
    </Card>
  );
}
