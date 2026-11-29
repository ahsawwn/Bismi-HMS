import { ArrowLeft, Download, Save } from "lucide-react";
import { useNavigate } from "react-router-dom";

import { Button } from "@/shared/components/ui/button";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";

interface PdfTemplateEditorHeaderProps {
  kind: string;
  name: string;
  onNameChange: (name: string) => void;
  paper: { width: number; height: number };
  onPaperChange: (axis: "width" | "height", value: number) => void;
  onDownload: () => void;
  onSave: () => void;
  downloading: boolean;
  saving: boolean;
  canEdit: boolean;
}

export function PdfTemplateEditorHeader({
  kind,
  name,
  onNameChange,
  paper,
  onPaperChange,
  onDownload,
  onSave,
  downloading,
  saving,
  canEdit,
}: PdfTemplateEditorHeaderProps) {
  const navigate = useNavigate();

  return (
    <header className="sticky top-0 z-20 flex flex-wrap items-end gap-3 border-b bg-card px-4 py-3">
      <Button variant="ghost" size="sm" onClick={() => navigate("/settings/templates")}>
        <ArrowLeft /> Back
      </Button>
      <div className="min-w-48 flex-1 space-y-1">
        <p className="text-xs text-muted-foreground">{kind}</p>
        <Input
          aria-label="Template name"
          value={name}
          onChange={(event) => onNameChange(event.target.value)}
          className="h-8"
        />
      </div>
      <div className="flex items-end gap-2">
        <div className="space-y-1">
          <Label htmlFor="paper-width" className="text-xs text-muted-foreground">Width (mm)</Label>
          <Input
            id="paper-width"
            type="number"
            min={1}
            value={paper.width}
            onChange={(event) => onPaperChange("width", Number(event.target.value))}
            className="h-8 w-24 tabular"
          />
        </div>
        <div className="space-y-1">
          <Label htmlFor="paper-height" className="text-xs text-muted-foreground">Height (mm)</Label>
          <Input
            id="paper-height"
            type="number"
            min={1}
            value={paper.height}
            onChange={(event) => onPaperChange("height", Number(event.target.value))}
            className="h-8 w-24 tabular"
          />
        </div>
      </div>
      <Button
        variant="outline"
        size="sm"
        onClick={onDownload}
        disabled={!canEdit || downloading}
      >
        <Download /> {downloading ? "Generating…" : "Download sample PDF"}
      </Button>
      <Button size="sm" onClick={onSave} disabled={!canEdit || saving}>
        <Save /> Save
      </Button>
    </header>
  );
}
