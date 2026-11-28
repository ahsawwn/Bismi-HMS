import { type ReactNode } from "react";
import { Controller, useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { Save } from "lucide-react";
import { toast } from "sonner";
import { z } from "zod";

import {
  useCreateShiftDefinition,
  useUpdateShiftDefinition,
} from "@/features/shifts/hooks/useShifts";
import {
  shiftCodeSchema,
  type ShiftDefinition,
} from "@/features/shifts/schemas/shiftSchema";
import { Button } from "@/shared/components/ui/button";
import { Checkbox } from "@/shared/components/ui/checkbox";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";

const formSchema = z.object({
  code: shiftCodeSchema,
  label: z.string().trim().min(1, "Label is required").max(50),
  active: z.boolean(),
  sortOrder: z.number().int().min(0).max(10_000),
});

type FormValues = z.infer<typeof formSchema>;

interface ShiftDefinitionFormProps {
  definition: ShiftDefinition | null;
  onSaved: () => void;
}

export function ShiftDefinitionForm({ definition, onSaved }: ShiftDefinitionFormProps) {
  const create = useCreateShiftDefinition();
  const update = useUpdateShiftDefinition();
  const form = useForm<FormValues>({
    resolver: zodResolver(formSchema),
    defaultValues: definition
      ? {
          code: definition.code,
          label: definition.label,
          active: definition.active,
          sortOrder: definition.sortOrder,
        }
      : { code: "", label: "", active: true, sortOrder: 0 },
  });
  const { control, register, formState } = form;
  const busy = create.isPending || update.isPending;

  const onSubmit = form.handleSubmit((values) => {
    const onError = (error: Error) => toast.error(error.message);
    const onSuccess = () => {
      toast.success(definition ? "Shift type updated" : "Shift type added");
      onSaved();
    };
    if (definition) {
      update.mutate(
        {
          id: definition.id,
          input: {
            label: values.label,
            active: values.active,
            sortOrder: values.sortOrder,
          },
        },
        { onSuccess, onError }
      );
      return;
    }
    create.mutate(
      { code: values.code, label: values.label, sortOrder: values.sortOrder },
      { onSuccess, onError }
    );
  });

  return (
    <form onSubmit={onSubmit} className="space-y-4">
      <Field id="shift-code" label="Code" error={formState.errors.code?.message}>
        <Input id="shift-code" {...register("code")} disabled={definition !== null} placeholder="weekend" />
      </Field>
      <Field id="shift-label" label="Label" error={formState.errors.label?.message}>
        <Input id="shift-label" {...register("label")} placeholder="Weekend" />
      </Field>
      <Field id="shift-sort" label="Sort order" error={formState.errors.sortOrder?.message}>
        <Input id="shift-sort" type="number" {...register("sortOrder", { valueAsNumber: true })} />
      </Field>
      <Controller
        control={control}
        name="active"
        render={({ field }) => (
          <Label className="flex items-center gap-2 text-sm font-normal">
            <Checkbox
              checked={field.value}
              onCheckedChange={(checked) => field.onChange(checked === true)}
            />
            Available when opening a shift
          </Label>
        )}
      />
      <div className="flex justify-end gap-2">
        <Button type="button" variant="outline" onClick={onSaved}>
          Cancel
        </Button>
        <Button type="submit" disabled={busy}>
          <Save /> {busy ? "Saving…" : "Save"}
        </Button>
      </div>
    </form>
  );
}

function Field({
  id,
  label,
  error,
  children,
}: {
  id: string;
  label: string;
  error?: string;
  children: ReactNode;
}) {
  return (
    <div className="space-y-1.5">
      <Label htmlFor={id}>{label}</Label>
      {children}
      {error && <p className="text-sm text-destructive">{error}</p>}
    </div>
  );
}
