import { ArrowLeft, Download, Save } from "lucide-react";
import { useNavigate } from "react-router-dom";

import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import {
  Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
} from "@/shared/components/ui/select";
import { paperPresetFor, type PaperPreset } from "./pdfTemplatePaper";

interface PdfTemplateEditorHeaderProps {
  kind: string;
  name: string;
  onNameChange: (name: string) => void;
  paper: { width: number; height: number };
  onPaperChange: (axis: "width" | "height", value: number) => void;
  onPaperPreset: (preset: PaperPreset) => void;
  onDownload: () => void;
  onSave: () => void;
  downloading: boolean;
  saving: boolean;
  dirty: boolean;
  canEdit: boolean;
  accent?: string;
}

export function PdfTemplateEditorHeader({
  kind, name, onNameChange, paper, onPaperChange, onPaperPreset, onDownload, onSave,
  downloading, saving, dirty, canEdit, accent,
}: PdfTemplateEditorHeaderProps) {
  const navigate = useNavigate();

  return (
    <header className="sticky top-0 z-20 border-b bg-card/95 backdrop-blur">
      {accent && <div className="h-0.5 w-full" style={{ backgroundColor: accent }} />}
      <div className="flex flex-wrap items-end gap-3 px-4 py-3">
        <Button variant="ghost" size="sm" onClick={() => navigate("/settings/templates")}>
          <ArrowLeft /> Templates
        </Button>
        <div className="min-w-52 flex-1 space-y-1">
          <div className="flex flex-wrap items-center gap-2">
            <Badge variant="outline" className="font-mono text-[10px]">{kind}</Badge>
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
        </div>
        <div className="flex items-center gap-2">
          <Button
            variant="outline"
            size="sm"
            onClick={onDownload}
            disabled={!canEdit || downloading}
          >
            <Download /> {downloading ? "Generating…" : "Sample PDF"}
          </Button>
          <Button size="sm" onClick={onSave} disabled={!canEdit || saving || !dirty}>
            <Save /> {saving ? "Saving…" : "Save"}
          </Button>
        </div>
      </div>
    </header>
  );
}
