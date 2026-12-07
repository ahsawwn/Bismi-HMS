import { useState } from "react";
import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { Plus } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Dialog, DialogBody, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle, DialogTrigger } from "@/shared/components/ui/dialog";
import { useDirtyGuard } from "@/shared/hooks/useDirtyGuard";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { MoneyInput, moneyInputOptions } from "@/shared/components/ui/money-input";
import { useCreateDoctor } from "../hooks/useDoctors";
import { createDoctorSchema, type CreateDoctorInput } from "../schemas/doctorSchema";
import { FieldError, FormErrorBanner } from "@/shared/components/ui/form";

const defaults: CreateDoctorInput = { name: "", specialty: null, specialtyDetail: null, defaultFeePaise: 0 };


export function AddDoctorDialog() {
  const [open, setOpen] = useState(false);
  const createDoctor = useCreateDoctor();
  const form = useForm<CreateDoctorInput>({ resolver: zodResolver(createDoctorSchema), defaultValues: defaults });
  const { register, formState } = form;

  function handleOpenChange(next: boolean) {
    setOpen(next);
    if (!next) {
      form.reset(defaults);
      createDoctor.reset();
    }
  }

  const onSubmit = form.handleSubmit((values) =>
    createDoctor.mutate(values, {
      onSuccess: () => {
        toast.success("Doctor added");
        handleOpenChange(false);
      },
      onError: (error) => toast.error(error.message),
    })
  );

  const guard = useDirtyGuard(form, () => handleOpenChange(false));

  return (
    <>
      <Dialog open={open} onOpenChange={(next) => (next ? handleOpenChange(true) : guard.requestClose())}>
        <DialogTrigger asChild>
          <Button size="sm"><Plus /> Add doctor</Button>
        </DialogTrigger>
        <DialogContent size="sm" {...guard.contentProps}>
          <DialogHeader>
            <DialogTitle>Add doctor</DialogTitle>
            <DialogDescription>Set the default consultation fee in Pakistani rupees.</DialogDescription>
          </DialogHeader>
          <form onSubmit={onSubmit}>
            <DialogBody>
              <FormErrorBanner mutation={createDoctor} />
              <div className="space-y-2">
                <Label htmlFor="doctor-name">Name</Label>
                <Input id="doctor-name" placeholder="Dr. Rao" {...register("name")} />
                <FieldError message={formState.errors.name?.message} />
              </div>
              <div className="space-y-2">
                <Label htmlFor="doctor-specialty">Specialty (optional)</Label>
                <Input id="doctor-specialty" placeholder="General physician" {...register("specialty")} />
                <FieldError message={formState.errors.specialty?.message} />
              </div>
              <div className="space-y-2">
                <Label htmlFor="doctor-specialty-detail">Specialty sub-category (optional)</Label>
                <Input id="doctor-specialty-detail" placeholder="e.g. Gynecologist, Obstetrician, Both"
                  {...register("specialtyDetail", { setValueAs: (value: string | null) => value?.trim() || null })} />
              </div>
              <div className="space-y-2">
                <Label htmlFor="doctor-fee">Default fee (PKR)</Label>
                <MoneyInput
                  id="doctor-fee"
                  {...register("defaultFeePaise", moneyInputOptions())}
                />
                <FieldError message={formState.errors.defaultFeePaise?.message} />
              </div>
            </DialogBody>
            <DialogFooter>
              <Button type="button" variant="outline" onClick={guard.requestClose}>Cancel</Button>
              <Button type="submit" loading={createDoctor.isPending}>
                {createDoctor.isPending ? "Saving…" : "Save doctor"}
              </Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}
