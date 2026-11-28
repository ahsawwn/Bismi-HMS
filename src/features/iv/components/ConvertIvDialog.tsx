import { useEffect } from "react";
import { Controller, useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { BedDouble } from "lucide-react";
import { toast } from "sonner";

import { FieldError } from "@/features/ipd/components/FormFields";
import { useBeds } from "@/features/ipd/hooks/useIpd";
import { Button } from "@/shared/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/shared/components/ui/dialog";
import { Label } from "@/shared/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { Textarea } from "@/shared/components/ui/textarea";
import { useConvertIvToIpd } from "../hooks/useIv";
import {
  convertIvToIpdSchema,
  type ConvertIvToIpdInput,
  type IvRecording,
} from "../schemas/ivSchema";

export function ConvertIvDialog({
  recording,
  open,
  onOpenChange,
}: {
  recording: IvRecording;
  open: boolean;
  onOpenChange: (open: boolean) => void;
}) {
  const beds = useBeds();
  const convert = useConvertIvToIpd();
  const availableBeds = (beds.data ?? []).filter((bed) => bed.status === "available");
  const form = useForm<ConvertIvToIpdInput>({
    resolver: zodResolver(convertIvToIpdSchema),
    defaultValues: { visitId: recording.visitId, bedId: 0, notes: null },
  });

  useEffect(() => {
    if (open) {
      form.reset({ visitId: recording.visitId, bedId: availableBeds[0]?.id ?? 0, notes: null });
    }
    // Bed availability can refresh without invalidating the open form.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [open, recording.visitId, form]);

  const onSubmit = form.handleSubmit((values) => {
    convert.mutate(
      {
        ...values,
        notes: values.notes?.trim() || null,
      },
      {
        onSuccess: (admission) => {
          toast.success(`${recording.patientName} admitted to bed ${admission.bedNumber}`);
          onOpenChange(false);
        },
        onError: (error) => toast.error(error.message),
      },
    );
  });

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>Convert OPD visit to IPD</DialogTitle>
          <DialogDescription>
            {recording.patientName} · IV: {recording.medicineName}. Assign an available bed to start the indoor stay.
          </DialogDescription>
        </DialogHeader>
        <form onSubmit={onSubmit} className="space-y-4">
          <div className="space-y-1.5">
            <Label htmlFor="iv-ipd-bed">Bed</Label>
            <Controller
              control={form.control}
              name="bedId"
              render={({ field }) => (
                <Select
                  value={field.value ? String(field.value) : ""}
                  onValueChange={(value) => field.onChange(Number(value))}
                >
                  <SelectTrigger id="iv-ipd-bed">
                    <SelectValue placeholder={availableBeds.length ? "Select a bed" : "No available beds"} />
                  </SelectTrigger>
                  <SelectContent>
                    {availableBeds.map((bed) => (
                      <SelectItem key={bed.id} value={String(bed.id)}>
                        {bed.wardName} · {bed.bedNumber}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
              )}
            />
            <FieldError message={form.formState.errors.bedId?.message} />
          </div>
          <div className="space-y-1.5">
            <Label htmlFor="iv-ipd-notes">Admission notes</Label>
            <Controller
              control={form.control}
              name="notes"
              render={({ field }) => (
                <Textarea
                  id="iv-ipd-notes"
                  rows={3}
                  value={field.value ?? ""}
                  onChange={(event) => field.onChange(event.target.value || null)}
                />
              )}
            />
          </div>
          <DialogFooter>
            <Button type="button" variant="outline" onClick={() => onOpenChange(false)}>
              Cancel
            </Button>
            <Button type="submit" loading={convert.isPending} disabled={availableBeds.length === 0}>
              <BedDouble /> Admit patient
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
