import { useEffect } from "react";
import { zodResolver } from "@hookform/resolvers/zod";
import { useForm } from "react-hook-form";
import { toast } from "sonner";

import { useAuth } from "@/features/auth/providers/AuthProvider";
import { canAccess, LAB_ROLES, VIAL_ROLES } from "@/features/auth/lib/roles";
import { CollectSamplesDialog } from "@/features/vials/components/CollectSamplesDialog";
import { usePermissions } from "@/features/auth/hooks/usePermissions";
import { Button } from "@/shared/components/ui/button";
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/shared/components/ui/dialog";
import { Label } from "@/shared/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/shared/components/ui/select";
import { formatMoney } from "@/shared/lib/utils";
import { ResultEditor } from "./result-entry/ResultEditor";
import { useRecordLabResult, useSetLabOrderStatus } from "../hooks/useLabs";
import {
  setLabOrderStatusSchema,
  type LabOrder,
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
      <DialogContent size="complex">
        <DialogHeader>
          <DialogTitle>Lab order #{order.id}</DialogTitle>
          <DialogDescription>
            {order.patientName ?? "Unknown patient"} · Visit #{order.visitId}
          </DialogDescription>
        </DialogHeader>
        <DialogBody>
          <div className="space-y-4">
            {order.status !== "cancelled" && canAccess(user?.role, VIAL_ROLES) && (
              <CollectSamplesDialog visitId={order.visitId} canReject={canRefuse} />
            )}
            {canRefuse ? (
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
                  <Button type="submit" loading={setStatus.isPending}>Update</Button>
                </div>
              </form>
            ) : (
              <div className="space-y-1">
                <Label>Status</Label>
                <p className="text-sm">{order.status.replace("_", " ")}</p>
              </div>
            )}

            {order.notes && <p className="text-sm text-muted-foreground">{order.notes}</p>}

            <div className="space-y-3">
              {order.items.map((item) => (
                <ResultEditor
                  key={item.id}
                  item={item}
                  visitId={order.visitId}
                  locked={order.status === "cancelled" || !canRefuse}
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
        </DialogBody>
        <DialogFooter>
          <Button variant="outline" onClick={() => onOpenChange(false)}>Close</Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
