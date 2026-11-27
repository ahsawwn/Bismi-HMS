import { useEffect } from "react";
import { zodResolver } from "@hookform/resolvers/zod";
import { useForm } from "react-hook-form";
import { toast } from "sonner";

import { useAuth } from "@/features/auth/providers/AuthProvider";
import { canAccess, LAB_ROLES } from "@/features/auth/lib/roles";
import { usePermissions } from "@/features/auth/hooks/usePermissions";
import { Button } from "@/shared/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/shared/components/ui/dialog";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/shared/components/ui/select";
import { formatMoney } from "@/shared/lib/utils";
import { isLabItemRefused, RefuseLabItemControl } from "./RefuseLabItemControl";
import { useRecordLabResult, useSetLabOrderStatus } from "../hooks/useLabs";
import {
  recordLabResultSchema,
  setLabOrderStatusSchema,
  type LabOrder,
  type RecordLabResultInput,
  type SetLabOrderStatusInput,
} from "../schemas/labSchema";

export function LabOrderDialog({
  order,
  open,
  onOpenChange,
}: {
  order: LabOrder | null;
  open: boolean;
  onOpenChange: (open: boolean) => void;
}) {
  const setStatus = useSetLabOrderStatus();
  const record = useRecordLabResult();
  const { user } = useAuth();
  const { canViewBilling } = usePermissions();
  const canRefuse = canAccess(user?.role, LAB_ROLES);
  const statusForm = useForm<SetLabOrderStatusInput>({
    resolver: zodResolver(setLabOrderStatusSchema),
    defaultValues: { status: order?.status ?? "ordered" },
  });

  useEffect(() => {
    if (open) statusForm.reset({ status: order?.status ?? "ordered" });
  }, [open, order, statusForm]);

  if (!order) return null;

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="max-h-[90vh] overflow-y-auto">
        <DialogHeader>
          <DialogTitle>Lab order #{order.id}</DialogTitle>
          <DialogDescription>
            {order.patientName ?? "Unknown patient"} · Visit #{order.visitId}
          </DialogDescription>
        </DialogHeader>
        <div className="space-y-4">
          <form
            onSubmit={statusForm.handleSubmit((values) =>
              setStatus.mutate(
                { id: order.id, input: values },
                {
                  onSuccess: () => toast.success("Order status updated"),
                  onError: (error) => toast.error(error.message),
                }
              )
            )}
            className="space-y-2"
          >
            <Label htmlFor="order-status">Status</Label>
            <div className="flex gap-2">
              <Select
                value={statusForm.watch("status")}
                onValueChange={(value) => statusForm.setValue("status", value as SetLabOrderStatusInput["status"])}
              >
                <SelectTrigger id="order-status" className="flex-1">
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  {(["ordered", "in_progress", "completed", "cancelled"] as const).map((status) => (
                    <SelectItem key={status} value={status}>
                      {status.replace("_", " ")}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
              <Button type="submit" disabled={setStatus.isPending}>Update</Button>
            </div>
          </form>

          {order.notes && <p className="text-sm text-muted-foreground">{order.notes}</p>}

          <div className="space-y-3">
            {order.items.map((item) => (
              <ResultEditor
                key={item.id}
                item={item}
                visitId={order.visitId}
                locked={order.status === "cancelled"}
                record={record}
                canRefuse={canRefuse}
                showPrice={canViewBilling}
              />
            ))}
          </div>
          {canViewBilling && (
            <div className="flex justify-end border-t pt-3 text-sm font-medium">
              Total: {formatMoney(
                order.items.reduce((sum, item) => sum + (item.pricePaise ?? 0), 0)
              )}
            </div>
          )}
        </div>
        <DialogFooter>
          <Button variant="outline" onClick={() => onOpenChange(false)}>Close</Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}

function ResultEditor({
  item,
  visitId,
  locked,
  record,
  canRefuse,
  showPrice,
}: {
  item: LabOrder["items"][number];
  visitId: number;
  locked: boolean;
  record: ReturnType<typeof useRecordLabResult>;
  canRefuse: boolean;
  showPrice: boolean;
}) {
  const form = useForm<RecordLabResultInput>({
    resolver: zodResolver(recordLabResultSchema),
    defaultValues: {
      resultValue: item.resultValue ?? "",
      resultNotes: item.resultNotes ?? "",
    },
  });
  const refused = isLabItemRefused(item);
  const readOnly = locked || refused;

  useEffect(() => {
    form.reset({ resultValue: item.resultValue ?? "", resultNotes: item.resultNotes ?? "" });
  }, [item, form]);

  return (
    <form
      onSubmit={form.handleSubmit((values) =>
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
      )}
      className="space-y-2 rounded-md border p-3"
    >
      <div className="flex items-center justify-between gap-2">
        <span className="text-sm font-medium">{item.testName}</span>
        <div className="flex items-center gap-2">
          {showPrice && item.pricePaise !== undefined && item.pricePaise !== null && (
            <span className="text-xs text-muted-foreground">{formatMoney(item.pricePaise)}</span>
          )}
        </div>
      </div>
      <RefuseLabItemControl
        item={item}
        visitId={visitId}
        locked={locked}
        canRefuse={canRefuse}
      />
      <div className="grid gap-2 sm:grid-cols-2">
        <div className="space-y-1">
          <Label htmlFor={`dialog-result-${item.id}`}>Result value</Label>
          <Input
            id={`dialog-result-${item.id}`}
            {...form.register("resultValue")}
            disabled={readOnly}
          />
        </div>
        <div className="space-y-1">
          <Label htmlFor={`dialog-notes-${item.id}`}>Notes</Label>
          <Input
            id={`dialog-notes-${item.id}`}
            {...form.register("resultNotes")}
            disabled={readOnly}
          />
        </div>
      </div>
      {!readOnly && (
        <Button type="submit" size="sm" disabled={record.isPending}>
          Save result
        </Button>
      )}
    </form>
  );
}
