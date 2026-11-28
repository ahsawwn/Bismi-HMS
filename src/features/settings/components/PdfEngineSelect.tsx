import { toast } from "sonner";

import { usePdfEngines, useSetPdfEngine } from "../hooks/usePdfTemplates";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/shared/components/ui/select";

/** Flips one kind only; the Rust builders remain the engine everywhere else. */
export function PdfEngineSelect({ kind, name }: { kind: string; name: string }) {
  const engines = usePdfEngines();
  const setEngine = useSetPdfEngine();

  return (
    <Select
      value={engines.data?.[kind] ?? "printpdf"}
      onValueChange={(engine) =>
        setEngine.mutate(
          { kind, engine },
          {
            onSuccess: () => toast.success(`${name} now uses ${engine}`),
            onError: (error) => toast.error(error.message),
          },
        )
      }
    >
      <SelectTrigger className="h-8 w-32" aria-label={`PDF engine for ${name}`}>
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="printpdf">printpdf</SelectItem>
        <SelectItem value="pdfme">pdfme</SelectItem>
      </SelectContent>
    </Select>
  );
}
