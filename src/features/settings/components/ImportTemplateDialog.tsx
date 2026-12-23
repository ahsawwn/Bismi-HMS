import { useMemo, useRef, useState, type ChangeEvent } from "react";
import { Controller, useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { FileUp, Upload } from "lucide-react";
import { useNavigate } from "react-router-dom";
import { toast } from "sonner";
import { z } from "zod";

import { useImportTemplateJson, useTemplates } from "../hooks/usePdfTemplates";
import {
  Dialog, DialogBody, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
  DialogTrigger,
} from "@/shared/components/ui/dialog";
import { Button } from "@/shared/components/ui/button";
import { FieldError, FormErrorBanner, FormField, FormLabel } from "@/shared/components/ui/form";
import { Input } from "@/shared/components/ui/input";
import {
  Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
} from "@/shared/components/ui/select";
import { Textarea } from "@/shared/components/ui/textarea";
import { useDirtyGuard } from "@/shared/hooks/useDirtyGuard";
import { builtinSizeFor, HIDDEN_TEMPLATE_KINDS, PAPER_PRESETS, paperPresetFor } from "./pdfTemplatePaper";

const formSchema = z.object({
  kind: z.string().min(1, "Choose a kind"),
  name: z.string().trim().min(1, "Name is required").max(120),
  paperPreset: z.enum(["a4", "a5", "letter"]),
  templateJson: z.string().trim().min(1, "Paste or choose a template JSON file"),
});
type FormValues = z.infer<typeof formSchema>;

const defaultValues: FormValues = { kind: "", name: "", paperPreset: "a4", templateJson: "" };

export function ImportTemplateDialog() {
  const [open, setOpen] = useState(false);
  const [jsonError, setJsonError] = useState<string | null>(null);
  const [customSize, setCustomSize] = useState<{ width: number; height: number } | undefined>(
    undefined,
  );
  const fileInput = useRef<HTMLInputElement>(null);
  const navigate = useNavigate();
  const templates = useTemplates();
  const importJson = useImportTemplateJson();

  const kinds = useMemo(() => {
    const visible = (templates.data ?? []).filter(
      (t) => !HIDDEN_TEMPLATE_KINDS.includes(t.kind as (typeof HIDDEN_TEMPLATE_KINDS)[number]),
    );
    return Array.from(new Set(visible.map((t) => t.kind))).sort();
  }, [templates.data]);

  const form = useForm<FormValues>({ resolver: zodResolver(formSchema), defaultValues });

  function handleOpenChange(next: boolean) {
    setOpen(next);
    if (!next) {
      form.reset(defaultValues);
      importJson.reset();
      setJsonError(null);
      setCustomSize(undefined);
    }
  }

  function handleFilePick(event: ChangeEvent<HTMLInputElement>) {
    const file = event.target.files?.[0];
    event.target.value = "";
    if (!file) return;
    const reader = new FileReader();
    reader.onload = () => {
      const text = typeof reader.result === "string" ? reader.result : "";
      form.setValue("templateJson", text, { shouldDirty: true, shouldValidate: true });
      setJsonError(null);
    };
    reader.readAsText(file);
  }

  const onSubmit = form.handleSubmit((values) => {
    try {
      JSON.parse(values.templateJson);
    } catch (error) {
      setJsonError(error instanceof Error ? error.message : "Invalid JSON");
      return;
    }
    setJsonError(null);
    const size = customSize ?? PAPER_PRESETS[values.paperPreset];
    importJson.mutate(
      {
        kind: values.kind,
        name: values.name,
        paperWidthMm: size.width,
        paperHeightMm: size.height,
        templateJson: values.templateJson,
      },
      {
        onSuccess: (created) => {
          toast.success("Template imported");
          handleOpenChange(false);
          navigate(`/settings/templates/${created.id}`);
        },
        onError: (error) => toast.error(error.message),
      },
    );
  });

  const guard = useDirtyGuard(form, () => handleOpenChange(false));

  return (
    <>
      <Dialog open={open} onOpenChange={(next) => (next ? handleOpenChange(true) : guard.requestClose())}>
        <DialogTrigger asChild>
          <Button size="sm" variant="outline">
            <FileUp /> Import JSON
          </Button>
        </DialogTrigger>
        <DialogContent size="sm" {...guard.contentProps}>
          <DialogHeader>
            <DialogTitle>Import a template</DialogTitle>
            <DialogDescription>
              Paste a pdfme template JSON, or choose a .json file, then assign it a kind and name.
            </DialogDescription>
          </DialogHeader>
          <form onSubmit={onSubmit}>
            <DialogBody>
              <FormErrorBanner mutation={importJson} />
              <FormField>
                <FormLabel required htmlFor="import-template-kind">Kind</FormLabel>
                <Controller
                  control={form.control}
                  name="kind"
                  render={({ field }) => (
                    <Select
                      value={field.value}
                      onValueChange={(value) => {
                        field.onChange(value);
                        const size = builtinSizeFor(templates.data, value);
                        const preset = size ? paperPresetFor(size.width, size.height) : undefined;
                        if (preset) {
                          form.setValue("paperPreset", preset);
                          setCustomSize(undefined);
                        } else if (size) {
                          // No standard preset matches this kind's own size (e.g. an
                          // 80mm thermal kind) — use it directly instead of falling
                          // back to A4.
                          setCustomSize(size);
                        } else {
                          form.setValue("paperPreset", "a4");
                          setCustomSize(undefined);
                        }
                      }}
                    >
                      <SelectTrigger id="import-template-kind" className="w-full">
                        <SelectValue placeholder="Select a kind" />
                      </SelectTrigger>
                      <SelectContent>
                        {kinds.map((k) => (
                          <SelectItem key={k} value={k}>{k}</SelectItem>
                        ))}
                      </SelectContent>
                    </Select>
                  )}
                />
                <FieldError message={form.formState.errors.kind?.message} />
              </FormField>

              <FormField>
                <FormLabel required htmlFor="import-template-name">Name</FormLabel>
                <Input id="import-template-name" placeholder="e.g. Imported Lab Report" {...form.register("name")} />
                <FieldError message={form.formState.errors.name?.message} />
              </FormField>

              <FormField>
                <FormLabel htmlFor="import-template-paper">Paper</FormLabel>
                {customSize ? (
                  <p className="rounded-md border bg-muted/40 px-3 py-2 text-sm tabular">
                    {customSize.width} × {customSize.height} mm (this kind&apos;s own size)
                  </p>
                ) : (
                  <Controller
                    control={form.control}
                    name="paperPreset"
                    render={({ field }) => (
                      <Select value={field.value} onValueChange={field.onChange}>
                        <SelectTrigger id="import-template-paper" className="w-full">
                          <SelectValue />
                        </SelectTrigger>
                        <SelectContent>
                          {Object.keys(PAPER_PRESETS).map((preset) => (
                            <SelectItem key={preset} value={preset}>{preset.toUpperCase()}</SelectItem>
                          ))}
                        </SelectContent>
                      </Select>
                    )}
                  />
                )}
              </FormField>

              <FormField>
                <div className="flex items-center justify-between">
                  <FormLabel required htmlFor="import-template-json">Template JSON</FormLabel>
                  <Button type="button" variant="ghost" size="sm" onClick={() => fileInput.current?.click()}>
                    <Upload /> Choose file…
                  </Button>
                  <input
                    ref={fileInput}
                    type="file"
                    accept=".json,application/json"
                    className="hidden"
                    onChange={handleFilePick}
                  />
                </div>
                <Textarea
                  id="import-template-json"
                  rows={8}
                  className="font-mono text-xs"
                  placeholder='{"schemas": [[...]], "basePdf": {...}}'
                  {...form.register("templateJson")}
                />
                <FieldError message={form.formState.errors.templateJson?.message ?? jsonError ?? undefined} />
              </FormField>
            </DialogBody>
            <DialogFooter>
              <Button type="button" variant="outline" onClick={guard.requestClose}>Cancel</Button>
              <Button type="submit" loading={importJson.isPending}>Import template</Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}
