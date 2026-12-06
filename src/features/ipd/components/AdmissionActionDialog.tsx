import { useEffect } from "react";
import { Controller, useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { toast } from "sonner";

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
import { FormErrorBanner } from "@/shared/components/ui/form";
import { useDirtyGuard } from "@/shared/hooks/useDirtyGuard";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/shared/components/ui/select";
import { useDischargePatient, useTransferPatient } from "../hooks/useIpd";
import {
  dischargeAdmissionSchema,
  transferAdmissionSchema,
  type Admission,
  type Bed,
  type DischargeAdmissionInput,
  type TransferAdmissionInput,
} from "../schemas/ipdSchema";
import { FieldError, NullableTextarea } from "./FormFields";

export type AdmissionAction = "discharge" | "transfer";

export function AdmissionActionDialog({
  action,
  admission,
  beds,
  onOpenChange,
}: {
  action: AdmissionAction;
  admission: Admission;
  beds: Bed[];
  onOpenChange: (open: boolean) => void;
}) {
  const dischargeForm = useForm<DischargeAdmissionInput>({
    resolver: zodResolver(dischargeAdmissionSchema),
    defaultValues: { notes: null },
  });
  const transferForm = useForm<TransferAdmissionInput>({
    resolver: zodResolver(transferAdmissionSchema),
    defaultValues: { toBedId: 0, reason: "" },
  });
  const discharge = useDischargePatient();
  const transfer = useTransferPatient();
  const destinations = beds.filter(
    (bed) => bed.status === "available" && bed.id !== admission.bedId,
  );

  useEffect(() => {
    dischargeForm.reset({ notes: null });
    transferForm.reset({ toBedId: 0, reason: "" });
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [admission.id, action]);

  const onDischarge = dischargeForm.handleSubmit((values) =>
    discharge.mutate(
      { id: admission.id, input: values },
      {
        onSuccess: () => { toast.success("Patient discharged"); onOpenChange(false); },
        onError: (error) => toast.error(error.message),
      },
    ),
  );

  const onTransfer = transferForm.handleSubmit((values) =>
    transfer.mutate(
      { id: admission.id, input: values },
      {
        onSuccess: () => { toast.success("Patient transferred"); onOpenChange(false); },
        onError: (error) => toast.error(error.message),
      },
    ),
  );

  const guard = useDirtyGuard(action === "discharge" ? dischargeForm : transferForm, () => onOpenChange(false));

  return (
    <>
      <Dialog open onOpenChange={(next) => !next && guard.requestClose()}>
        <DialogContent {...guard.contentProps}>
          <DialogHeader>
            <DialogTitle>
              {action === "discharge" ? "Discharge patient" : "Transfer patient"}
            </DialogTitle>
            <DialogDescription>
              {admission.patientName} · Bed {admission.bedNumber} ({admission.wardName})
            </DialogDescription>
          </DialogHeader>
          {action === "discharge" ? (
            <form onSubmit={onDischarge}>
              <DialogBody>
                <FormErrorBanner mutation={discharge} />
                <NullableTextarea
                  id="discharge-notes"
                  control={dischargeForm.control}
                  name="notes"
                  label="Discharge notes (optional)"
                />
              </DialogBody>
              <DialogFooter>
                <Button type="button" variant="outline" onClick={guard.requestClose}>Cancel</Button>
                <Button type="submit" loading={discharge.isPending}>Discharge</Button>
              </DialogFooter>
            </form>
          ) : (
            <form onSubmit={onTransfer}>
              <DialogBody>
                <FormErrorBanner mutation={transfer} />
                <div className="space-y-2">
                  <Label htmlFor="transfer-bed">Destination bed</Label>
                  <Controller
                    control={transferForm.control}
                    name="toBedId"
                    render={({ field }) => (
                      <Select
                        value={field.value ? String(field.value) : ""}
                        onValueChange={(value) => field.onChange(Number(value))}
                      >
                        <SelectTrigger id="transfer-bed"><SelectValue placeholder="Select bed" /></SelectTrigger>
                        <SelectContent>
                          {destinations.map((bed) => (
                            <SelectItem key={bed.id} value={String(bed.id)}>
                              {bed.wardName} · {bed.bedNumber}
                            </SelectItem>
                          ))}
                        </SelectContent>
                      </Select>
                    )}
                  />
                  <FieldError message={transferForm.formState.errors.toBedId?.message} />
                </div>
                <div className="space-y-2">
                  <Label htmlFor="transfer-reason">Reason</Label>
                  <Input
                    id="transfer-reason"
                    placeholder="Clinical observation"
                    {...transferForm.register("reason")}
                  />
                  <FieldError message={transferForm.formState.errors.reason?.message} />
                </div>
              </DialogBody>
              <DialogFooter>
                <Button type="button" variant="outline" onClick={guard.requestClose}>Cancel</Button>
                <Button type="submit" disabled={transfer.isPending || destinations.length === 0}>
                  Transfer
                </Button>
              </DialogFooter>
            </form>
          )}
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}
