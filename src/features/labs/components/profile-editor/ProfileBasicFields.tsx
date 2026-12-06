import type { ReactNode } from "react";
import type { UseFormReturn } from "react-hook-form";

import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { Textarea } from "@/shared/components/ui/textarea";
import type { UpdateLabProfileInput } from "../../schemas/labSchema";
import { FormMessage } from "@/shared/components/ui/form";

const emptyToNull = (value: unknown) =>
  typeof value === "string" && value.trim() === "" ? null : value;

function Field({ id, label, error, children }: { id: string; label: string; error?: string; children: ReactNode }) {
  return (
    <div className="grid gap-1.5">
      <Label htmlFor={id}>{label}</Label>
      {children}
      {error && <FormMessage>{error}</FormMessage>}
    </div>
  );
}

export function ProfileBasicFields({ form }: { form: UseFormReturn<UpdateLabProfileInput> }) {
  const { register, formState } = form;
  return (
    <div className="space-y-4">
      <div className="grid gap-4 sm:grid-cols-3">
        <div className="sm:col-span-2">
          <Field id="profile-name" label="Name" error={formState.errors.name?.message}>
            <Input id="profile-name" placeholder="Complete Blood Count" {...register("name")} />
          </Field>
        </div>
        <Field id="profile-code" label="Code" error={formState.errors.code?.message}>
          <Input
            id="profile-code"
            placeholder="CBC"
            className="font-mono uppercase"
            {...register("code", { setValueAs: emptyToNull })}
          />
        </Field>
      </div>
      <div className="grid gap-4 sm:grid-cols-2">
        <Field id="profile-category" label="Category">
          <Input id="profile-category" placeholder="Haematology" {...register("category", { setValueAs: emptyToNull })} />
        </Field>
        <Field id="profile-sample" label="Sample type">
          <Input id="profile-sample" placeholder="Blood" {...register("sampleType", { setValueAs: emptyToNull })} />
        </Field>
      </div>
      <Field id="profile-description" label="Description">
        <Textarea id="profile-description" rows={2} {...register("description", { setValueAs: emptyToNull })} />
      </Field>
    </div>
  );
}
