import { useEffect } from "react";
import { useForm, Controller } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import {
  Dialog, DialogBody, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
} from "@/shared/components/ui/dialog";
import { FormErrorBanner } from "@/shared/components/ui/form";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { Textarea } from "@/shared/components/ui/textarea";
import { useDonorScreening, useSaveDonorScreening } from "../hooks/useBloodBank";
import {
  MP_MARKERS, SCREENING_MARKERS, saveDonorScreeningSchema, type SaveDonorScreeningInput,
} from "../schemas/bloodbankSchema";

const MARKER_LABEL: Record<string, string> = { reactive: "Reactive", non_reactive: "Non-reactive", pending: "Pending" };
const MP_LABEL: Record<string, string> = { positive: "Positive", negative: "Negative", pending: "Pending" };

function MarkerField({ label, value, onChange, options, labels }: {
  label: string; value: string | null; onChange: (value: string | null) => void;
  options: readonly string[]; labels: Record<string, string>;
}) {
  return (
    <div className="grid gap-1.5">
      <Label>{label}</Label>
      <Select value={value ?? undefined} onValueChange={(next) => onChange(next)}>
        <SelectTrigger><SelectValue placeholder="Not entered" /></SelectTrigger>
        <SelectContent>
          {options.map((option) => <SelectItem key={option} value={option}>{labels[option]}</SelectItem>)}
        </SelectContent>
      </Select>
    </div>
  );
}

/** Bench entry: donor HB + the 6 screening markers, one row per blood unit. */
export function DonorScreeningDialog({ unitId, bagNumber, onClose }: {
  unitId: number; bagNumber: string; onClose: () => void;
}) {
  const existing = useDonorScreening(unitId);
  const save = useSaveDonorScreening();
  const form = useForm<SaveDonorScreeningInput>({
    resolver: zodResolver(saveDonorScreeningSchema),
    defaultValues: {
      bloodUnitId: unitId, hb: null, hbMethod: null, hbsag: null, antiHcv: null,
      hiv: null, typhidot: null, vdrl: null, mp: null, notes: null,
    },
  });

  useEffect(() => {
    if (!existing.data) return;
    form.reset({
      bloodUnitId: unitId,
      hb: existing.data.hb,
      hbMethod: existing.data.hbMethod,
      hbsag: existing.data.hbsag as SaveDonorScreeningInput["hbsag"],
      antiHcv: existing.data.antiHcv as SaveDonorScreeningInput["antiHcv"],
      hiv: existing.data.hiv as SaveDonorScreeningInput["hiv"],
      typhidot: existing.data.typhidot as SaveDonorScreeningInput["typhidot"],
      vdrl: existing.data.vdrl as SaveDonorScreeningInput["vdrl"],
      mp: existing.data.mp as SaveDonorScreeningInput["mp"],
      notes: existing.data.notes,
    });
  }, [existing.data, unitId, form]);

  const onSubmit = form.handleSubmit((values) => {
    save.mutate(values, {
      onSuccess: () => { toast.success(`Screening saved for bag ${bagNumber}`); onClose(); },
      onError: (error) => toast.error(error.message),
    });
  });

  return (
    <Dialog open onOpenChange={(next) => !next && !save.isPending && onClose()}>
      <DialogContent size="form">
        <DialogHeader>
          <DialogTitle>Donor screening — Bag {bagNumber}</DialogTitle>
          <DialogDescription>Required before this unit can be issued. HBsAg, Anti-HCV, HIV, Typhidot, VDRL and MP.</DialogDescription>
        </DialogHeader>
        <form onSubmit={onSubmit}>
          <DialogBody className="space-y-4">
            <FormErrorBanner mutation={save} />
            <div className="grid gap-4 sm:grid-cols-2">
              <div className="grid gap-1.5">
                <Label htmlFor="donor-hb">Donor HGB (g/dL)</Label>
                <Controller control={form.control} name="hb" render={({ field }) => (
                  <Input id="donor-hb" type="number" step="0.1" min={0} max={25}
                    value={field.value ?? ""} onChange={(e) => field.onChange(e.target.value === "" ? null : Number(e.target.value))} />
                )} />
              </div>
              <div className="grid gap-1.5">
                <Label htmlFor="donor-hb-method">HB method</Label>
                <Controller control={form.control} name="hbMethod" render={({ field }) => (
                  <Input id="donor-hb-method" placeholder="Sahli, HemoCue…" value={field.value ?? ""}
                    onChange={(e) => field.onChange(e.target.value === "" ? null : e.target.value)} />
                )} />
              </div>
            </div>
            <div className="grid gap-3 sm:grid-cols-3">
              <Controller control={form.control} name="hbsag" render={({ field }) => (
                <MarkerField label="HBsAg" value={field.value} onChange={field.onChange} options={SCREENING_MARKERS} labels={MARKER_LABEL} />
              )} />
              <Controller control={form.control} name="antiHcv" render={({ field }) => (
                <MarkerField label="Anti-HCV" value={field.value} onChange={field.onChange} options={SCREENING_MARKERS} labels={MARKER_LABEL} />
              )} />
              <Controller control={form.control} name="hiv" render={({ field }) => (
                <MarkerField label="HIV" value={field.value} onChange={field.onChange} options={SCREENING_MARKERS} labels={MARKER_LABEL} />
              )} />
              <Controller control={form.control} name="typhidot" render={({ field }) => (
                <MarkerField label="Typhidot" value={field.value} onChange={field.onChange} options={SCREENING_MARKERS} labels={MARKER_LABEL} />
              )} />
              <Controller control={form.control} name="vdrl" render={({ field }) => (
                <MarkerField label="VDRL" value={field.value} onChange={field.onChange} options={SCREENING_MARKERS} labels={MARKER_LABEL} />
              )} />
              <Controller control={form.control} name="mp" render={({ field }) => (
                <MarkerField label="MP" value={field.value} onChange={field.onChange} options={MP_MARKERS} labels={MP_LABEL} />
              )} />
            </div>
            <div className="grid gap-1.5">
              <Label htmlFor="screening-notes">Notes</Label>
              <Controller control={form.control} name="notes" render={({ field }) => (
                <Textarea id="screening-notes" rows={2} value={field.value ?? ""}
                  onChange={(e) => field.onChange(e.target.value === "" ? null : e.target.value)} />
              )} />
            </div>
          </DialogBody>
          <DialogFooter>
            <Button type="button" variant="outline" onClick={onClose}>Cancel</Button>
            <Button type="submit" loading={save.isPending}>Save screening</Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
