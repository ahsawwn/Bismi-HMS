import { useEffect, useState } from "react";
import { zodResolver } from "@hookform/resolvers/zod";
import { useForm } from "react-hook-form";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Label } from "@/shared/components/ui/label";
import { Textarea } from "@/shared/components/ui/textarea";
import { formatMoney } from "@/shared/lib/utils";
import { isLabItemRefused, RefuseLabItemControl } from "../RefuseLabItemControl";
import { useClearLabResultOverride, type useRecordLabResult } from "../../hooks/useLabs";
import {
  recordLabResultSchema,
  type LabOrderItem,
  type RecordLabResultInput,
} from "../../schemas/labSchema";
import { ResultValueField } from "./ResultValueField";

const MIN_OVERRIDE_REASON = 10;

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
    defaultValues: {
      resultValue: item.resultValue ?? "",
      resultNotes: item.resultNotes ?? "",
      manualOverride: false,
      manualReason: null,
    },
  });
  const [overriding, setOverriding] = useState(false);
  const [overrideReason, setOverrideReason] = useState("");
  const clearOverride = useClearLabResultOverride();
  const readOnly = locked || isLabItemRefused(item);
  const canSave = !readOnly && (!item.isCalculated || overriding);

  useEffect(() => {
    form.reset({
      resultValue: item.resultValue ?? "",
      resultNotes: item.resultNotes ?? "",
      manualOverride: false,
      manualReason: null,
    });
    setOverriding(false);
    setOverrideReason("");
  }, [item, form]);

  const submit = form.handleSubmit((values) => {
    if (overriding && overrideReason.trim().length < MIN_OVERRIDE_REASON) {
      toast.error(`Override reason must be at least ${MIN_OVERRIDE_REASON} characters`);
      return;
    }
    record.mutate(
      {
        id: item.id,
        input: {
          resultValue: values.resultValue?.trim() || null,
          resultNotes: values.resultNotes?.trim() || null,
          manualOverride: overriding,
          manualReason: overriding ? overrideReason.trim() : null,
        },
      },
      {
        onSuccess: () => {
          toast.success(overriding ? "Override saved" : "Result saved");
          setOverriding(false);
          setOverrideReason("");
        },
        onError: (error) => toast.error(error.message),
      }
    );
  });

  const revertOverride = () =>
    clearOverride.mutate(
      { id: item.id },
      {
        onSuccess: () => toast.success("Reverted to auto-computed"),
        onError: (error) => toast.error(error.message),
      }
    );

  return (
    <form onSubmit={submit} className="space-y-4 rounded-xl border bg-card p-4 shadow-sm sm:p-5">
      <div className="flex flex-wrap items-start justify-between gap-3 border-b pb-3">
        <div className="space-y-0.5">
          <p className="text-[11px] font-medium uppercase tracking-wider text-muted-foreground">Test</p>
          <span className="text-base font-semibold">{item.testName}</span>
        </div>
        {showPrice && item.pricePaise != null && (
          <span className="tabular rounded-md bg-muted/60 px-2 py-1 text-sm font-medium">
            {formatMoney(item.pricePaise)}
          </span>
        )}
      </div>

      <RefuseLabItemControl item={item} visitId={visitId} locked={locked} canRefuse={canRefuse} />

      <div className="grid gap-4 md:grid-cols-2">
        <ResultValueField
          item={item}
          value={form.watch("resultValue") ?? ""}
          onChange={(value) => form.setValue("resultValue", value, { shouldDirty: true })}
          disabled={readOnly}
          overriding={overriding}
          onStartOverride={() => setOverriding(true)}
          onRevertOverride={() => revertOverride()}
          revertPending={clearOverride.isPending}
        />
        <div className="space-y-2">
          <Label htmlFor={`result-notes-${item.id}`} className="text-sm font-medium">Notes</Label>
          <Textarea
            id={`result-notes-${item.id}`}
            {...form.register("resultNotes")}
            disabled={!canSave}
            rows={2}
            placeholder="Optional — sample quality, method, or context"
            className="min-h-11 resize-y text-base"
          />
        </div>
      </div>

      {overriding && (
        <div className="space-y-2">
          <Label htmlFor={`override-reason-${item.id}`} className="text-sm font-medium">
            Reason for override
          </Label>
          <Textarea
            id={`override-reason-${item.id}`}
            value={overrideReason}
            onChange={(event) => setOverrideReason(event.target.value)}
            rows={2}
            placeholder={`Why is this value entered by hand? (min ${MIN_OVERRIDE_REASON} characters)`}
            className="min-h-11 resize-y text-base"
          />
        </div>
      )}

      {canSave && (
        <div className="flex justify-end gap-2">
          {overriding && (
            <Button
              type="button"
              variant="ghost"
              size="sm"
              onClick={() => {
                setOverriding(false);
                setOverrideReason("");
                form.setValue("resultValue", item.resultValue ?? "");
              }}
            >
              Cancel
            </Button>
          )}
          <Button type="submit" size="sm" loading={record.isPending} className="w-full sm:w-auto">
            {overriding ? "Save override" : "Save result"}
          </Button>
        </div>
      )}
    </form>
  );
}
