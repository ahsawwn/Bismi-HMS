import { useState } from "react";
import { Copy, Download, Pencil, RotateCcw, Trash2 } from "lucide-react";
import { useNavigate } from "react-router-dom";
import { toast } from "sonner";

import { useAuthStatus } from "@/features/auth/hooks/useAuth";
import {
  useDeleteTemplate,
  useDuplicateTemplate,
  useResetTemplateToBuiltin,
  useSetActiveTemplate,
} from "../hooks/usePdfTemplates";
import { exportTemplateJson } from "../api/pdfTemplateApi";
import type { PdfTemplate } from "../schemas/pdfTemplateSchema";
import {
  AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent,
  AlertDialogDescription, AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
  AlertDialogTrigger,
} from "@/shared/components/ui/alert-dialog";
import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import {
  Dialog, DialogBody, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
  DialogTrigger,
} from "@/shared/components/ui/dialog";
import { FieldError, FormField, FormLabel } from "@/shared/components/ui/form";
import { Input } from "@/shared/components/ui/input";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/shared/components/ui/tooltip";

function downloadJsonText(text: string, filename: string): void {
  const blob = new Blob([text], { type: "application/json" });
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = filename;
  document.body.appendChild(anchor);
  anchor.click();
  anchor.remove();
  window.setTimeout(() => URL.revokeObjectURL(url), 30_000);
}

function DuplicateTemplateDialog({ template }: { template: PdfTemplate }) {
  const [open, setOpen] = useState(false);
  const [newName, setNewName] = useState(`${template.name} (copy)`);
  const navigate = useNavigate();
  const duplicate = useDuplicateTemplate();

  function handleOpenChange(next: boolean) {
    setOpen(next);
    if (next) setNewName(`${template.name} (copy)`);
    duplicate.reset();
  }

  function submit() {
    const trimmed = newName.trim();
    if (!trimmed) return;
    duplicate.mutate(
      { id: template.id, input: { newName: trimmed } },
      {
        onSuccess: (created) => {
          toast.success("Template duplicated");
          handleOpenChange(false);
          navigate(`/settings/templates/${created.id}`);
        },
        onError: (error) => toast.error(error.message),
      },
    );
  }

  return (
    <Dialog open={open} onOpenChange={handleOpenChange}>
      <DialogTrigger asChild>
        <Button variant="ghost" size="icon" aria-label={`Duplicate ${template.name}`}>
          <Copy />
        </Button>
      </DialogTrigger>
      <DialogContent size="confirm">
        <DialogHeader>
          <DialogTitle>Duplicate this template?</DialogTitle>
          <DialogDescription>
            Creates a new, inactive copy of {template.name} that you can edit independently.
          </DialogDescription>
        </DialogHeader>
        <DialogBody>
          <FormField>
            <FormLabel required htmlFor="duplicate-template-name">New name</FormLabel>
            <Input
              id="duplicate-template-name"
              value={newName}
              onChange={(event) => setNewName(event.target.value)}
              maxLength={120}
            />
            <FieldError message={newName.trim() ? undefined : "Name is required"} />
          </FormField>
        </DialogBody>
        <DialogFooter>
          <Button variant="outline" onClick={() => handleOpenChange(false)}>Cancel</Button>
          <Button onClick={submit} loading={duplicate.isPending} disabled={!newName.trim()}>
            Duplicate
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}

export function PrintTemplateActions({ template }: { template: PdfTemplate }) {
  const navigate = useNavigate();
  const auth = useAuthStatus();
  const isAdmin = auth.data?.currentUser?.role === "admin";
  const setActive = useSetActiveTemplate();
  const reset = useResetTemplateToBuiltin();
  const deleteTemplate = useDeleteTemplate();

  async function handleExport() {
    try {
      const json = await exportTemplateJson(template.id);
      downloadJsonText(json, `${template.kind}-${template.id}.json`);
      toast.success("Template JSON downloaded");
    } catch (error) {
      toast.error(error instanceof Error ? error.message : "Could not export template");
    }
  }

  return (
    <div className="flex justify-end gap-1">
      <Button
        variant="ghost"
        size="icon"
        aria-label={`Edit ${template.name}`}
        onClick={() => navigate(`/settings/templates/${template.id}`)}
      >
        <Pencil />
      </Button>

      <DuplicateTemplateDialog template={template} />

      {template.isActive ? (
        <Badge variant="secondary" className="self-center">Active</Badge>
      ) : (
        <Button
          variant="outline"
          size="sm"
          disabled={setActive.isPending}
          onClick={() =>
            setActive.mutate(template.id, {
              onSuccess: () => toast.success(`${template.name} is now active`),
              onError: (error) => toast.error(error.message),
            })
          }
        >
          Set Active
        </Button>
      )}

      {template.isBuiltin && (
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
                  reset.mutate(template.id, {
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
      )}

      <Button variant="ghost" size="icon" aria-label={`Export ${template.name}`} onClick={() => void handleExport()}>
        <Download />
      </Button>

      {isAdmin && !template.isBuiltin && (
        template.isActive ? (
          <Tooltip>
            <TooltipTrigger asChild>
              <span>
                <Button variant="ghost" size="icon" aria-label={`Delete ${template.name}`} disabled>
                  <Trash2 />
                </Button>
              </span>
            </TooltipTrigger>
            <TooltipContent>Make another template active first</TooltipContent>
          </Tooltip>
        ) : (
          <AlertDialog>
            <AlertDialogTrigger asChild>
              <Button variant="ghost" size="icon" aria-label={`Delete ${template.name}`}>
                <Trash2 />
              </Button>
            </AlertDialogTrigger>
            <AlertDialogContent>
              <AlertDialogHeader>
                <AlertDialogTitle>Delete this template?</AlertDialogTitle>
                <AlertDialogDescription>
                  {template.name} will be permanently deleted. This cannot be undone.
                </AlertDialogDescription>
              </AlertDialogHeader>
              <AlertDialogFooter>
                <AlertDialogCancel>Cancel</AlertDialogCancel>
                <AlertDialogAction
                  variant="destructive"
                  disabled={deleteTemplate.isPending}
                  onClick={() =>
                    deleteTemplate.mutate(template.id, {
                      onSuccess: () => toast.success("Template deleted"),
                      onError: (error) => toast.error(error.message),
                    })
                  }
                >
                  Delete
                </AlertDialogAction>
              </AlertDialogFooter>
            </AlertDialogContent>
          </AlertDialog>
        )
      )}
    </div>
  );
}
