import { useMemo, useState } from "react";
import { Controller, useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { Plus } from "lucide-react";
import { useNavigate } from "react-router-dom";
import { toast } from "sonner";
import { z } from "zod";

import { useCreateTemplate, useDuplicateTemplate, useTemplates } from "../hooks/usePdfTemplates";
import {
  Dialog, DialogBody, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
  DialogTrigger,
} from "@/shared/components/ui/dialog";
import { Button } from "@/shared/components/ui/button";
import { FieldError, FormErrorBanner, FormField, FormLabel } from "@/shared/components/ui/form";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { RadioGroup, RadioGroupItem } from "@/shared/components/ui/radio-group";
import {
  Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
} from "@/shared/components/ui/select";
import { useDirtyGuard } from "@/shared/hooks/useDirtyGuard";
import {
  builtinSizeFor, HIDDEN_TEMPLATE_KINDS, PAPER_PRESETS, paperPresetFor, type PaperPreset,
} from "./pdfTemplatePaper";

const formSchema = z.object({
  kind: z.string().min(1, "Choose a kind"),
  name: z.string().trim().min(1, "Name is required").max(120),
  mode: z.enum(["blank", "duplicate"]),
  paperPreset: z.enum(["a4", "a5", "letter"]),
});
type FormValues = z.infer<typeof formSchema>;

const defaultValues: FormValues = { kind: "", name: "", mode: "blank", paperPreset: "a4" };

export function NewTemplateDialog() {
  const [open, setOpen] = useState(false);
  const [customSize, setCustomSize] = useState<{ width: number; height: number } | undefined>(
    undefined,
  );
  const navigate = useNavigate();
  const templates = useTemplates();
  const create = useCreateTemplate();
  const duplicate = useDuplicateTemplate();

  const kinds = useMemo(() => {
    const visible = (templates.data ?? []).filter(
      (t) => !HIDDEN_TEMPLATE_KINDS.includes(t.kind as (typeof HIDDEN_TEMPLATE_KINDS)[number]),
    );
    return Array.from(new Set(visible.map((t) => t.kind))).sort();
  }, [templates.data]);

  const form = useForm<FormValues>({ resolver: zodResolver(formSchema), defaultValues });
  const kind = form.watch("kind");
  const mode = form.watch("mode");

  function handleOpenChange(next: boolean) {
    setOpen(next);
    if (!next) {
      form.reset(defaultValues);
      setCustomSize(undefined);
      create.reset();
      duplicate.reset();
    }
  }

  const onSubmit = form.handleSubmit((values) => {
    const rows = templates.data ?? [];
    if (values.mode === "duplicate") {
      const active = rows.find((t) => t.kind === values.kind && t.isActive);
      if (!active) {
        toast.error("No active template found for this kind");
        return;
      }
      duplicate.mutate(
        { id: active.id, input: { newName: values.name } },
        {
          onSuccess: (created) => {
            toast.success("Template duplicated");
            handleOpenChange(false);
            navigate(`/settings/templates/${created.id}`);
          },
          onError: (error) => toast.error(error.message),
        },
      );
      return;
    }

    const builtin = rows.find((t) => t.kind === values.kind && t.isBuiltin);
    if (!builtin) {
      toast.error("No built-in template found for this kind");
      return;
    }
    const size = customSize ?? PAPER_PRESETS[values.paperPreset];
    create.mutate(
      {
        kind: values.kind,
        name: values.name,
        paperWidthMm: size.width,
        paperHeightMm: size.height,
        templateJson: builtin.templateJson,
      },
      {
        onSuccess: (created) => {
          toast.success("Template created");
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
          <Button size="sm">
            <Plus /> New Template
          </Button>
        </DialogTrigger>
        <DialogContent size="sm" {...guard.contentProps}>
          <DialogHeader>
            <DialogTitle>New template</DialogTitle>
            <DialogDescription>
              Start a new document template for a kind, from its built-in layout or a copy of the
              kind's active template.
            </DialogDescription>
          </DialogHeader>
          <form onSubmit={onSubmit}>
            <DialogBody>
              <FormErrorBanner mutation={[create, duplicate]} />
              <FormField>
                <FormLabel required htmlFor="new-template-kind">Kind</FormLabel>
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
                      <SelectTrigger id="new-template-kind" className="w-full">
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
                <FormLabel required htmlFor="new-template-name">Name</FormLabel>
                <Input id="new-template-name" placeholder="e.g. Lab Report (Clinic B)" {...form.register("name")} />
                <FieldError message={form.formState.errors.name?.message} />
              </FormField>

              <FormField>
                <FormLabel>Start from</FormLabel>
                <Controller
                  control={form.control}
                  name="mode"
                  render={({ field }) => (
                    <RadioGroup value={field.value} onValueChange={field.onChange} className="gap-2">
                      <div className="flex items-center gap-2">
                        <RadioGroupItem id="new-template-mode-blank" value="blank" />
                        <Label htmlFor="new-template-mode-blank">Blank (built-in layout)</Label>
                      </div>
                      <div className="flex items-center gap-2">
                        <RadioGroupItem id="new-template-mode-duplicate" value="duplicate" disabled={!kind} />
                        <Label htmlFor="new-template-mode-duplicate">Duplicate the active template</Label>
                      </div>
                    </RadioGroup>
                  )}
                />
              </FormField>

              <FormField>
                <FormLabel htmlFor="new-template-paper">Paper</FormLabel>
                {customSize ? (
                  <p className="rounded-md border bg-muted/40 px-3 py-2 text-sm tabular">
                    {customSize.width} × {customSize.height} mm (this kind&apos;s own size)
                  </p>
                ) : (
                  <Controller
                    control={form.control}
                    name="paperPreset"
                    render={({ field }) => (
                      <Select
                        value={field.value}
                        onValueChange={(value) => field.onChange(value as PaperPreset)}
                        disabled={mode === "duplicate"}
                      >
                        <SelectTrigger id="new-template-paper" className="w-full">
                          <SelectValue />
                        </SelectTrigger>
                        <SelectContent>
                          {(Object.keys(PAPER_PRESETS) as PaperPreset[]).map((preset) => (
                            <SelectItem key={preset} value={preset}>{preset.toUpperCase()}</SelectItem>
                          ))}
                        </SelectContent>
                      </Select>
                    )}
                  />
                )}
                {mode === "duplicate" && (
                  <p className="text-xs text-muted-foreground">
                    The new template keeps the active template's paper size.
                  </p>
                )}
              </FormField>
            </DialogBody>
            <DialogFooter>
              <Button type="button" variant="outline" onClick={guard.requestClose}>Cancel</Button>
              <Button type="submit" loading={create.isPending || duplicate.isPending}>
                Create template
              </Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}
