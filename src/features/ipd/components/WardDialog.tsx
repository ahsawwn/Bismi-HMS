import { useEffect, useState } from "react";
import { Controller, useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { Plus } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Checkbox } from "@/shared/components/ui/checkbox";
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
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
import { useCreateWard, useUpdateWard } from "../hooks/useIpd";
import {
  updateWardSchema,
  wardTypeSchema,
  type CreateWardInput,
  type UpdateWardInput,
  type Ward,
  type WardType,
} from "../schemas/ipdSchema";
import { FieldError, NullableInput, NullableTextarea } from "./FormFields";

const WARD_TYPES: WardType[] = wardTypeSchema.options;

const createDefaults: CreateWardInput = {
  name: "",
  wardType: "general",
  floor: null,
  notes: null,
};

export function WardDialog({ ward, open, onOpenChange }: {
  ward?: Ward;
  open?: boolean;
  onOpenChange?: (open: boolean) => void;
}) {
  const [internalOpen, setInternalOpen] = useState(false);
  const isOpen = open ?? internalOpen;
  const setOpen = (next: boolean) => {
    setInternalOpen(next);
    onOpenChange?.(next);
  };
  const defaults: UpdateWardInput = ward
    ? { name: ward.name, wardType: ward.wardType, floor: ward.floor, notes: ward.notes, active: ward.active }
    : { ...createDefaults, active: true };
  const form = useForm<UpdateWardInput>({
    resolver: zodResolver(updateWardSchema),
    defaultValues: defaults,
  });
  const create = useCreateWard();
  const update = useUpdateWard();

  useEffect(() => {
    form.reset(defaults);
    // Reset only when the edited ward changes; form is stable across renders.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [ward?.id]);

  const onSubmit = form.handleSubmit((values) => {
    if (ward) {
      update.mutate(
        { id: ward.id, input: values },
        {
          onSuccess: () => { toast.success("Ward updated"); setOpen(false); },
          onError: (error) => toast.error(error.message),
        },
      );
    } else {
      create.mutate(values, {
        onSuccess: () => { toast.success("Ward added"); setOpen(false); },
        onError: (error) => toast.error(error.message),
      });
    }
  });

  const guard = useDirtyGuard(form, () => {
    setOpen(false);
    form.reset(defaults);
  });

  return (
    <>
      <Dialog
        open={isOpen}
        onOpenChange={(next) => (next ? setOpen(true) : guard.requestClose())}
      >
        {!ward && (
          <DialogTrigger asChild>
            <Button size="sm"><Plus /> Add ward</Button>
          </DialogTrigger>
        )}
        <DialogContent size="sm" {...guard.contentProps}>
          <DialogHeader>
            <DialogTitle>{ward ? "Edit ward" : "Add ward"}</DialogTitle>
            <DialogDescription>Wards group beds by type and floor.</DialogDescription>
          </DialogHeader>
          <form onSubmit={onSubmit}>
            <DialogBody>
              <FormErrorBanner mutation={[create, update]} />
              <div className="space-y-2">
                <Label htmlFor="ward-name">Name</Label>
                <Input id="ward-name" placeholder="Main ward" {...form.register("name")} />
                <FieldError message={form.formState.errors.name?.message} />
              </div>
              <div className="space-y-2">
                <Label htmlFor="ward-type">Type</Label>
                <Controller
                  control={form.control}
                  name="wardType"
                  render={({ field }) => (
                    <Select value={field.value} onValueChange={(value) => field.onChange(value as WardType)}>
                      <SelectTrigger id="ward-type"><SelectValue /></SelectTrigger>
                      <SelectContent>
                        {WARD_TYPES.map((type) => (
                          <SelectItem key={type} value={type}>{type.replace("_", " ")}</SelectItem>
                        ))}
                      </SelectContent>
                    </Select>
                  )}
                />
              </div>
              <NullableInput
                id="ward-floor"
                control={form.control}
                name="floor"
                label="Floor (optional)"
                placeholder="Ground"
              />
              <NullableTextarea
                id="ward-notes"
                control={form.control}
                name="notes"
                label="Notes (optional)"
              />
              {ward && (
                <div className="flex items-center gap-2">
                  <Controller
                    control={form.control}
                    name="active"
                    render={({ field }) => (
                      <Checkbox
                        id="ward-active"
                        checked={field.value}
                        onCheckedChange={(checked) => field.onChange(checked === true)}
                      />
                    )}
                  />
                  <Label htmlFor="ward-active">Ward is active</Label>
                </div>
              )}
            </DialogBody>
            <DialogFooter>
              <Button type="button" variant="outline" onClick={guard.requestClose}>Cancel</Button>
              <Button type="submit" loading={create.isPending || update.isPending}>
                {ward ? "Save ward" : "Add ward"}
              </Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}
