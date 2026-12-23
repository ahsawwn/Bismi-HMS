import { Controller, type UseFormReturn } from "react-hook-form";

import { Checkbox } from "@/shared/components/ui/checkbox";
import { Label } from "@/shared/components/ui/label";
import type { UpdateLabTestInput } from "../../schemas/labSchema";
import { FormulaField } from "./FormulaField";
import { ResultTypeField } from "./ResultTypeField";

/** Right column of the test editor: result type, calculated toggle, active flag. */
export function TestTypePanel({
  form,
  calculated,
  onCalculatedChange,
  typeLock,
  showActive,
}: {
  form: UseFormReturn<UpdateLabTestInput>;
  calculated: boolean;
  onCalculatedChange: (next: boolean) => void;
  typeLock: string | null;
  showActive: boolean;
}) {
  const resultType = form.watch("resultType");
  return (
    <div className="space-y-5 rounded-lg border bg-muted/30 p-4">
      <Controller
        control={form.control}
        name="resultType"
        render={({ field }) => (
          <ResultTypeField value={field.value} onChange={field.onChange} lockReason={typeLock} />
        )}
      />
      {resultType === "numeric" && (
        <FormulaField
          calculated={calculated}
          onCalculatedChange={onCalculatedChange}
          formula={form.watch("formula")}
          onFormulaChange={(value) => form.setValue("formula", value || null, { shouldDirty: true })}
          ownCode={form.watch("code")}
        />
      )}
      <div className="flex items-center gap-2">
        <Checkbox
          id="lab-external"
          checked={form.watch("isExternal")}
          onCheckedChange={(checked) => form.setValue("isExternal", checked === true, { shouldDirty: true })}
        />
        <Label htmlFor="lab-external">Performed at an external lab (IDC)</Label>
      </div>
      {showActive && (
        <div className="flex items-center gap-2">
          <Checkbox
            id="lab-active"
            checked={form.watch("active")}
            onCheckedChange={(checked) => form.setValue("active", checked === true, { shouldDirty: true })}
          />
          <Label htmlFor="lab-active">Available for new orders</Label>
        </div>
      )}
    </div>
  );
}
