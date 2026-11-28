import { useEffect } from "react";
import { zodResolver } from "@hookform/resolvers/zod";
import { useForm } from "react-hook-form";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { formatMoney } from "@/shared/lib/utils";
import { isLabItemRefused, RefuseLabItemControl } from "../RefuseLabItemControl";
import type { useRecordLabResult } from "../../hooks/useLabs";
import {
  recordLabResultSchema,
  type LabOrderItem,
  type RecordLabResultInput,
} from "../../schemas/labSchema";
import { ResultValueField } from "./ResultValueField";

/** Shared result-entry form. Prices render only when `showPrice` (never for lab/doctor). */
export function ResultEditor({
  item,
  visitId,
  locked,
  record,
  canRefuse,
  showPrice = false,
}: {
  item: LabOrderItem;
  visitId: number;
  locked: boolean;
  record: ReturnType<typeof useRecordLabResult>;
  canRefuse: boolean;
  showPrice?: boolean;
}) {
  const form = useForm<RecordLabResultInput>({
    resolver: zodResolver(recordLabResultSchema),
    defaultValues: { resultValue: item.resultValue ?? "", resultNotes: item.resultNotes ?? "" },
  });
  const readOnly = locked || isLabItemRefused(item);
  const canSave = !readOnly && !item.isCalculated;

  useEffect(() => {
    form.reset({ resultValue: item.resultValue ?? "", resultNotes: item.resultNotes ?? "" });
  }, [item, form]);

  const submit = form.handleSubmit((values) =>
    record.mutate(
      {
        id: item.id,
        input: {
          resultValue: values.resultValue?.trim() || null,
          resultNotes: values.resultNotes?.trim() || null,
        },
      },
      {
        onSuccess: () => toast.success("Result saved"),
        onError: (error) => toast.error(error.message),
      }
    )
  );

  return (
    <form onSubmit={submit} className="space-y-2 rounded-md border p-3">
      <div className="flex items-center justify-between gap-2">
        <span className="text-sm font-medium">{item.testName}</span>
        {showPrice && item.pricePaise != null && (
          <span className="tabular text-xs text-muted-foreground">{formatMoney(item.pricePaise)}</span>
        )}
      </div>
      <RefuseLabItemControl item={item} visitId={visitId} locked={locked} canRefuse={canRefuse} />
      <div className="grid gap-2 sm:grid-cols-2">
        <ResultValueField
          item={item}
          value={form.watch("resultValue") ?? ""}
          onChange={(value) => form.setValue("resultValue", value, { shouldDirty: true })}
          disabled={!canSave}
        />
        <div className="space-y-1">
          <Label htmlFor={`result-notes-${item.id}`}>Notes</Label>
          <Input
            id={`result-notes-${item.id}`}
            {...form.register("resultNotes")}
            disabled={!canSave}
          />
        </div>
      </div>
      {canSave && (
        <Button type="submit" size="sm" loading={record.isPending}>
          Save result
        </Button>
      )}
    </form>
  );
}
