import { useState, type ReactNode } from "react";
import { zodResolver } from "@hookform/resolvers/zod";
import { useForm } from "react-hook-form";
import { toast } from "sonner";
import { z } from "zod";

import { Button } from "@/shared/components/ui/button";
import {
  Dialog, DialogBody, DialogContent, DialogFooter, DialogHeader, DialogTitle, DialogTrigger,
} from "@/shared/components/ui/dialog";
import { Checkbox } from "@/shared/components/ui/checkbox";
import { FieldError, FormErrorBanner, FormLabel } from "@/shared/components/ui/form";
import { Input } from "@/shared/components/ui/input";
import { useDirtyGuard } from "@/shared/hooks/useDirtyGuard";
import type { VialType } from "../api/vialApi";
import { useSaveVialType } from "../hooks/useVials";

const blank = (value: unknown) => (value === "" || value === null || value === undefined ? null : value);
const schema = z.object({
  code: z.string().trim().min(1, "Enter a short code").max(20),
  name: z.string().trim().min(1, "Enter a name").max(60),
  capColor: z.preprocess(blank, z.string().regex(/^#[0-9a-fA-F]{6}$/, "Use a colour like #7C3AED").nullable()),
  defaultVolumeMl: z.preprocess((value) => (blank(value) === null ? null : Number(value)),
    z.number().positive().max(5000).nullable()),
  commonUses: z.preprocess(blank, z.string().max(200).nullable()),
  active: z.boolean(),
  sortOrder: z.number().int(),
});
type Values = z.infer<typeof schema>;

export function VialTypeDialog({ type, trigger }: { type: VialType | null; trigger: ReactNode }) {
  const [open, setOpen] = useState(false);
  const save = useSaveVialType();
  const defaults: Values = type
    ? { ...type }
    : { code: "", name: "", capColor: null, defaultVolumeMl: null, commonUses: null, active: true, sortOrder: 100 };
  const form = useForm<z.input<typeof schema>, unknown, Values>({ resolver: zodResolver(schema), defaultValues: defaults });
  const close = () => {
    setOpen(false);
    form.reset(defaults);
    save.reset();
  };
  const guard = useDirtyGuard(form, close);
  const onSubmit = form.handleSubmit((values) =>
    save.mutate({ id: type?.id ?? null, input: values }, {
      onSuccess: () => {
        toast.success("Tube type saved");
        close();
      },
      onError: (error) => toast.error(error.message),
    }));
  const errors = form.formState.errors;
  const field = (name: keyof Values, label: string, required = false, placeholder?: string) => (
    <div className="flex flex-col gap-1.5">
      <FormLabel htmlFor={`vial-${name}`} required={required}>{label}</FormLabel>
      <Input id={`vial-${name}`} placeholder={placeholder} {...form.register(name)} />
      <FieldError message={errors[name]?.message} />
    </div>
  );

  return (
    <>
      <Dialog open={open} onOpenChange={(next) => (next ? setOpen(true) : guard.requestClose())}>
        <DialogTrigger asChild>{trigger}</DialogTrigger>
        <DialogContent size="sm" {...guard.contentProps}>
          <DialogHeader>
            <DialogTitle>{type ? `Edit ${type.name}` : "New tube type"}</DialogTitle>
          </DialogHeader>
          <form onSubmit={onSubmit}>
            <DialogBody className="space-y-4">
              <FormErrorBanner mutation={save} />
              <div className="grid gap-4 sm:grid-cols-2">
                {field("code", "Code", true, "EDTA")}
                {field("name", "Name", true, "EDTA (purple top)")}
                {field("capColor", "Cap colour", false, "#7C3AED")}
                {field("defaultVolumeMl", "Usual volume (mL)", false, "3")}
              </div>
              {field("commonUses", "Common uses", false, "CBC, ESR, HbA1c")}
              <label className="flex items-center gap-2 text-sm">
                <Checkbox checked={form.watch("active")}
                  onCheckedChange={(checked) => form.setValue("active", checked === true, { shouldDirty: true })} />
                Active
              </label>
            </DialogBody>
            <DialogFooter>
              <Button type="button" variant="outline" onClick={guard.requestClose}>Cancel</Button>
              <Button type="submit" loading={save.isPending}>Save</Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}
