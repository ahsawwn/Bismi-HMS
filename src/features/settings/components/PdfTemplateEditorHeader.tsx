import { useState } from "react";
import { AlertTriangle, ArrowLeft, Copy, Download, RotateCcw, Save, Star } from "lucide-react";

import { Alert, AlertDescription } from "@/shared/components/ui/alert";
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
import { Label } from "@/shared/components/ui/label";
import {
  Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
} from "@/shared/components/ui/select";
import { paperPresetFor, type PaperPreset } from "./pdfTemplatePaper";

interface SaveAsDialogProps {
  defaultName: string;
  onSaveAs: (newName: string) => void;
  saving: boolean;
}

function SaveAsDialog({ defaultName, onSaveAs, saving }: SaveAsDialogProps) {
  const [open, setOpen] = useState(false);
  const [newName, setNewName] = useState(`${defaultName} (copy)`);

  function handleOpenChange(next: boolean) {
    setOpen(next);
    if (next) setNewName(`${defaultName} (copy)`);
  }

  function submit() {
    const trimmed = newName.trim();
    if (!trimmed) return;
    onSaveAs(trimmed);
    setOpen(false);
  }

  return (
    <Dialog open={open} onOpenChange={handleOpenChange}>
      <DialogTrigger asChild>
        <Button variant="outline" size="sm">
          <Copy /> Save As…
        </Button>
      </DialogTrigger>
      <DialogContent size="confirm">
        <DialogHeader>
          <DialogTitle>Save as a new template</DialogTitle>
          <DialogDescription>
            Creates a new, inactive copy with your current edits and opens it.
          </DialogDescription>
        </DialogHeader>
        <DialogBody>
          <FormField>
            <FormLabel required htmlFor="save-as-name">New name</FormLabel>
            <Input
              id="save-as-name"
              value={newName}
              onChange={(event) => setNewName(event.target.value)}
              maxLength={120}
            />
            <FieldError message={newName.trim() ? undefined : "Name is required"} />
          </FormField>
        </DialogBody>
        <DialogFooter>
          <Button variant="outline" onClick={() => handleOpenChange(false)}>Cancel</Button>
          <Button onClick={submit} loading={saving} disabled={!newName.trim()}>
            Save As
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}

interface PdfTemplateEditorHeaderProps {
  kind: string;
  name: string;
  onNameChange: (name: string) => void;
  paper: { width: number; height: number };
  onPaperChange: (axis: "width" | "height", value: number) => void;
  onPaperPreset: (preset: PaperPreset) => void;
  widthWarning: boolean;
  onDownload: () => void;
  onSave: () => void;
  onSaveAs: (newName: string) => void;
  onActivate: () => void;
  onReset: () => void;
  onClose: () => void;
  isActive: boolean;
  isBuiltin: boolean;
  downloading: boolean;
  saving: boolean;
  savingAs: boolean;
  activating: boolean;
  resetting: boolean;
  dirty: boolean;
  canEdit: boolean;
  accent?: string;
}

export function PdfTemplateEditorHeader({
  kind, name, onNameChange, paper, onPaperChange, onPaperPreset, widthWarning,
  onDownload, onSave, onSaveAs, onActivate, onReset, onClose,
  isActive, isBuiltin, downloading, saving, savingAs, activating, resetting, dirty, canEdit, accent,
}: PdfTemplateEditorHeaderProps) {
  return (
    <header className="sticky top-0 z-20 border-b bg-card/95 backdrop-blur">
      {accent && <div className="h-0.5 w-full" style={{ backgroundColor: accent }} />}
      <div className="flex flex-wrap items-end gap-3 px-4 py-3">
        <Button variant="ghost" size="sm" onClick={onClose}>
          <ArrowLeft /> Templates
        </Button>
        <div className="min-w-52 flex-1 space-y-1">
          <div className="flex flex-wrap items-center gap-2">
            <Badge variant="outline" className="font-mono text-[10px]">{kind}</Badge>
            {isBuiltin && <Badge variant="secondary">Built-in</Badge>}
            {dirty && <Badge variant="secondary">Unsaved changes</Badge>}
          </div>
          <Input
            aria-label="Template name"
            value={name}
            onChange={(event) => onNameChange(event.target.value)}
            className="h-9 font-medium"
          />
        </div>
        <div className="flex flex-wrap items-end gap-2">
          <div className="space-y-1.5">
            <Label htmlFor="paper-preset" className="text-xs text-muted-foreground">Preset</Label>
            <Select
              value={paperPresetFor(paper.width, paper.height)}
              onValueChange={(value) => onPaperPreset(value as PaperPreset)}
            >
              <SelectTrigger id="paper-preset" className="h-9 w-28">
                <SelectValue placeholder="Custom" />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value="a4">A4</SelectItem>
                <SelectItem value="a5">A5</SelectItem>
                <SelectItem value="letter">Letter</SelectItem>
              </SelectContent>
            </Select>
          </div>
          <div className="space-y-1.5">
            <Label htmlFor="paper-width" className="text-xs text-muted-foreground">Width (mm)</Label>
            <Input
              id="paper-width"
              type="number"
              min={1}
              value={paper.width}
              onChange={(event) => onPaperChange("width", Number(event.target.value))}
              className="h-9 w-24 tabular"
            />
          </div>
          <div className="space-y-1.5">
            <Label htmlFor="paper-height" className="text-xs text-muted-foreground">Height (mm)</Label>
            <Input
              id="paper-height"
              type="number"
              min={1}
              value={paper.height}
              onChange={(event) => onPaperChange("height", Number(event.target.value))}
              className="h-9 w-24 tabular"
            />
          </div>
          {widthWarning && (
            <Alert variant="warning" className="w-64 py-2">
              <AlertTriangle className="h-4 w-4" />
              <AlertDescription className="text-xs">
                Changing an 80mm template&apos;s width may break the printed layout.
              </AlertDescription>
            </Alert>
          )}
        </div>
        <div className="flex flex-wrap items-center gap-2">
          <Button
            variant="outline"
            size="sm"
            onClick={onDownload}
            disabled={!canEdit || downloading}
          >
            <Download /> {downloading ? "Generating…" : "Sample PDF"}
          </Button>
          <SaveAsDialog defaultName={name} onSaveAs={onSaveAs} saving={savingAs} />
          {isBuiltin && (
            <AlertDialog>
              <AlertDialogTrigger asChild>
                <Button variant="outline" size="sm" disabled={resetting}>
                  <RotateCcw /> {resetting ? "Resetting…" : "Reset to built-in"}
                </Button>
              </AlertDialogTrigger>
              <AlertDialogContent>
                <AlertDialogHeader>
                  <AlertDialogTitle>Reset this template?</AlertDialogTitle>
                  <AlertDialogDescription>
                    Your saved edits to {name} and any unsaved changes will be discarded and the
                    built-in layout restored.
                  </AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                  <AlertDialogCancel>Cancel</AlertDialogCancel>
                  <AlertDialogAction variant="destructive" disabled={resetting} onClick={onReset}>
                    Reset
                  </AlertDialogAction>
                </AlertDialogFooter>
              </AlertDialogContent>
            </AlertDialog>
          )}
          {isActive ? (
            <Badge variant="secondary" className="h-9 px-3 py-0 text-sm leading-9">Active</Badge>
          ) : (
            <Button variant="outline" size="sm" onClick={onActivate} disabled={activating}>
              <Star /> {activating ? "Activating…" : "Set Active"}
            </Button>
          )}
          <Button size="sm" onClick={onSave} disabled={!canEdit || saving || !dirty}>
            <Save /> {saving ? "Saving…" : "Save"}
          </Button>
        </div>
      </div>
    </header>
  );
}
