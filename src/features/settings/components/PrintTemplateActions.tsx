import { Copy, Pencil, RotateCcw } from "lucide-react";
import { useNavigate } from "react-router-dom";
import { toast } from "sonner";

import { useResetPdfTemplate } from "../hooks/usePdfTemplates";
import type { PdfTemplate } from "../schemas/pdfTemplateSchema";
import {
  AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent,
  AlertDialogDescription, AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
  AlertDialogTrigger,
} from "@/shared/components/ui/alert-dialog";
import { Button } from "@/shared/components/ui/button";

export function downloadTemplateCopy(template: PdfTemplate): void {
  const blob = new Blob([template.templateJson], { type: "application/json" });
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = `${template.kind}-copy.json`;
  document.body.appendChild(anchor);
  anchor.click();
  anchor.remove();
  window.setTimeout(() => URL.revokeObjectURL(url), 30_000);
  toast.success("Template JSON downloaded");
}

export function PrintTemplateActions({ template }: { template: PdfTemplate }) {
  const navigate = useNavigate();
  const reset = useResetPdfTemplate();

  return (
    <div className="flex justify-end gap-1">
      <Button
        variant="ghost"
        size="icon"
        aria-label={`Edit ${template.name}`}
        onClick={() => navigate(`/settings/templates/${template.kind}/edit`)}
      >
        <Pencil />
      </Button>
      <Button
        variant="ghost"
        size="icon"
        aria-label={`Duplicate ${template.name}`}
        onClick={() => downloadTemplateCopy(template)}
      >
        <Copy />
      </Button>
      <AlertDialog>
        <AlertDialogTrigger asChild>
          <Button variant="ghost" size="icon" aria-label={`Reset ${template.name}`}>
            <RotateCcw />
          </Button>
        </AlertDialogTrigger>
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>Reset this template?</AlertDialogTitle>
            <AlertDialogDescription>
              Your edits to {template.name} will be discarded and the built-in layout restored.
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel>Cancel</AlertDialogCancel>
            <AlertDialogAction
              variant="destructive"
              disabled={reset.isPending}
              onClick={() =>
                reset.mutate(template.kind, {
                  onSuccess: () => toast.success("Template reset to built-in"),
                  onError: (error) => toast.error(error.message),
                })
              }
            >
              Reset
            </AlertDialogAction>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
    </div>
  );
}
