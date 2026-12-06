import { zodResolver } from "@hookform/resolvers/zod";
import { Controller, useForm } from "react-hook-form";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import {
  Dialog, DialogBody, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
} from "@/shared/components/ui/dialog";
import { FieldError, FormErrorBanner } from "@/shared/components/ui/form";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { Textarea } from "@/shared/components/ui/textarea";
import { useGuardedClose } from "@/shared/hooks/useGuardedClose";
import { useCreateRequest } from "../hooks/useBloodBank";
import { componentLabel } from "../lib/bloodbank";
import { COMPONENTS, createRequestSchema, URGENCIES, type CreateRequestInput } from "../schemas/bloodbankSchema";

const INDICATIONS = ["surgery", "anemia", "thrombocytopenia", "trauma", "obstetric hemorrhage", "coagulopathy"];

export function BloodRequestDialog({ visitId, onClose }: { visitId: number; onClose: () => void }) {
  const create = useCreateRequest();
  const form = useForm<CreateRequestInput>({
    resolver: zodResolver(createRequestSchema),
    defaultValues: { visitId, component: "prbc", unitsRequested: 1, urgency: "routine", indication: "", notes: "" },
  });
  const guard = useGuardedClose(form.formState.isDirty, onClose);
  const submit = form.handleSubmit((input) =>
    create.mutate(input, {
      onSuccess: () => { toast.success("Blood request sent to the lab"); onClose(); },
      onError: (error) => toast.error(error.message),
    }),
  );

  return (
    <>
      <Dialog open onOpenChange={(next) => !next && guard.requestClose()}>
        <DialogContent size="sm" {...guard.contentProps}>
          <DialogHeader>
            <DialogTitle>Request blood</DialogTitle>
            <DialogDescription>The lab groups the patient, cross-matches compatible units and issues them.</DialogDescription>
          </DialogHeader>
          <form onSubmit={submit}>
            <DialogBody>
              <FormErrorBanner mutation={create} />
              <div className="grid gap-3 sm:grid-cols-3">
                <div className="grid gap-1.5">
                  <Label htmlFor="req-component">Component</Label>
                  <Controller control={form.control} name="component" render={({ field }) => (
                    <Select value={field.value} onValueChange={field.onChange}>
                      <SelectTrigger id="req-component"><SelectValue /></SelectTrigger>
                      <SelectContent>{COMPONENTS.map((c) => <SelectItem key={c} value={c}>{componentLabel(c)}</SelectItem>)}</SelectContent>
                    </Select>
                  )} />
                </div>
                <div className="grid gap-1.5">
                  <Label htmlFor="req-units">Units</Label>
                  <Input id="req-units" type="number" min={1} max={10} className="tabular"
                    {...form.register("unitsRequested", { valueAsNumber: true })} />
                  <FieldError message={form.formState.errors.unitsRequested?.message} />
                </div>
                <div className="grid gap-1.5">
                  <Label htmlFor="req-urgency">Urgency</Label>
                  <Controller control={form.control} name="urgency" render={({ field }) => (
                    <Select value={field.value} onValueChange={field.onChange}>
                      <SelectTrigger id="req-urgency"><SelectValue /></SelectTrigger>
                      <SelectContent>{URGENCIES.map((u) => <SelectItem key={u} value={u} className="capitalize">{u}</SelectItem>)}</SelectContent>
                    </Select>
                  )} />
                </div>
              </div>
              <div className="grid gap-1.5">
                <Label htmlFor="req-indication">Indication</Label>
                <Input id="req-indication" list="blood-indications" {...form.register("indication")} />
                <datalist id="blood-indications">{INDICATIONS.map((i) => <option key={i} value={i} />)}</datalist>
              </div>
              <div className="grid gap-1.5">
                <Label htmlFor="req-notes">Notes</Label>
                <Textarea id="req-notes" rows={2} {...form.register("notes")} />
              </div>
            </DialogBody>
            <DialogFooter>
              <Button type="button" variant="outline" onClick={guard.requestClose}>Cancel</Button>
              <Button type="submit" loading={create.isPending}>Send request</Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}
