import { Controller, type UseFormReturn } from "react-hook-form";

import { Label } from "@/shared/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { FieldError } from "@/shared/components/ui/form";
import { useExpensePeople } from "../hooks/useExpenses";
import { EXPENSE_KINDS, expenseKindLabel, type CreateExpenseInput } from "../schemas/expenseSchema";

const NOBODY = "none";

/** "For whom" (a staff member or doctor, optional) and the expense's kind. */
export function ExpenseAttributionFields({ form }: { form: UseFormReturn<CreateExpenseInput> }) {
  const people = useExpensePeople();
  const type = form.watch("attributedToType");
  const id = form.watch("attributedToId");
  const current = type && id ? `${type}:${id}` : NOBODY;

  function choose(value: string) {
    const [kind, rawId] = value.split(":");
    const isPerson = kind === "staff" || kind === "doctor";
    form.setValue("attributedToType", isPerson ? kind : null, { shouldDirty: true });
    form.setValue("attributedToId", isPerson ? Number(rawId) : null, { shouldDirty: true, shouldValidate: true });
  }

  return (
    <div className="grid gap-4 sm:grid-cols-2">
      <div className="flex flex-col gap-1.5">
        <Label htmlFor="expense-person">For (optional)</Label>
        <Select value={current} onValueChange={choose}>
          <SelectTrigger id="expense-person">
            <SelectValue placeholder={people.isPending ? "Loading…" : "Nobody"} />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value={NOBODY}>Nobody (general expense)</SelectItem>
            {(people.data ?? []).map((person) => (
              <SelectItem key={`${person.kind}:${person.id}`} value={`${person.kind}:${person.id}`}>
                {person.name} · {person.kind === "doctor" ? "Doctor" : "Staff"}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
        <FieldError message={form.formState.errors.attributedToId?.message ?? people.error?.message} />
      </div>
      <div className="flex flex-col gap-1.5">
        <Label htmlFor="expense-kind">Kind</Label>
        <Controller
          control={form.control}
          name="expenseKind"
          render={({ field }) => (
            <Select value={field.value} onValueChange={field.onChange}>
              <SelectTrigger id="expense-kind">
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                {EXPENSE_KINDS.map((kind) => (
                  <SelectItem key={kind} value={kind}>
                    {expenseKindLabel(kind)}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          )}
        />
      </div>
    </div>
  );
}
