import { useEffect, useState } from "react";
import { Controller, useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { Plus } from "lucide-react";
import { toast } from "sonner";

import { useAuth } from "@/features/auth/providers/AuthProvider";
import { Button } from "@/shared/components/ui/button";
import { Checkbox } from "@/shared/components/ui/checkbox";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
} from "@/shared/components/ui/dialog";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { ControlledMoneyInput } from "@/shared/components/ui/money-input";
import { useCreateLabTest, useUpdateLabTest } from "../hooks/useLabs";
import {
  updateLabTestSchema,
  type CreateLabTestInput,
  type LabTest,
  type UpdateLabTestInput,
} from "../schemas/labSchema";

const defaults: CreateLabTestInput = {
  name: "",
  category: null,
  sampleType: null,
  pricePaise: 0,
  referenceRange: null,
  unit: null,
};

const emptyToNull = (value: unknown) => (value === "" ? null : String(value));

export function LabTestDialog({
  test,
  open: controlledOpen,
  onOpenChange: controlledOnOpenChange,
}: {
  test?: LabTest;
  open?: boolean;
  onOpenChange?: (open: boolean) => void;
}) {
  const [internalOpen, setInternalOpen] = useState(false);
  const open = controlledOpen ?? internalOpen;
  const { user } = useAuth();
  const canSetPrice = user?.role === "admin";
  const create = useCreateLabTest();
  const update = useUpdateLabTest();
  const form = useForm<UpdateLabTestInput>({
    resolver: zodResolver(updateLabTestSchema),
    defaultValues: { ...defaults, active: true },
  });

  useEffect(() => {
    if (!open) return;
    form.reset(
      test
        ? {
            name: test.name,
            category: test.category,
            sampleType: test.sampleType,
            pricePaise: test.pricePaise ?? 0,
            referenceRange: test.referenceRange,
            unit: test.unit,
            active: test.active,
          }
        : { ...defaults, active: true }
    );
  }, [open, test, form]);

  function handleOpenChange(next: boolean) {
    if (controlledOnOpenChange) controlledOnOpenChange(next);
    else setInternalOpen(next);
    if (!next) {
      create.reset();
      update.reset();
    }
  }

  const onSubmit = form.handleSubmit((values) => {
    const fields: CreateLabTestInput = {
      name: values.name.trim(),
      category: values.category?.trim() || null,
      sampleType: values.sampleType?.trim() || null,
      pricePaise: canSetPrice ? values.pricePaise : 0,
      referenceRange: values.referenceRange?.trim() || null,
      unit: values.unit?.trim() || null,
    };
    if (test) {
      update.mutate(
        { id: test.id, input: { ...fields, active: values.active } },
        {
          onSuccess: () => {
            toast.success("Lab test updated");
            handleOpenChange(false);
          },
          onError: (error) => toast.error(error.message),
        }
      );
    } else {
      create.mutate(fields, {
        onSuccess: () => {
          toast.success("Lab test added");
          handleOpenChange(false);
        },
        onError: (error) => toast.error(error.message),
      });
    }
  });

  return (
    <Dialog open={open} onOpenChange={handleOpenChange}>
      {controlledOpen === undefined && (
        <DialogTrigger asChild>
          <Button size="sm" variant={test ? "ghost" : "default"}>
            {test ? "Edit" : <><Plus /> New test</>}
          </Button>
        </DialogTrigger>
      )}
      <DialogContent className="max-h-[90vh] overflow-y-auto">
        <DialogHeader>
          <DialogTitle>{test ? "Edit lab test" : "Add lab test"}</DialogTitle>
          <DialogDescription>
            {canSetPrice
              ? "Prices are charged as unpaid lab charges when an order is placed."
              : "Test details used when an order is placed. Prices are set by an administrator."}
          </DialogDescription>
        </DialogHeader>
        <form onSubmit={onSubmit} className="space-y-4">
          <div className="space-y-2">
            <Label htmlFor="lab-name">Name</Label>
            <Input id="lab-name" {...form.register("name")} />
            {form.formState.errors.name && (
              <p role="alert" className="mt-1.5 text-sm text-destructive">
                {form.formState.errors.name.message}
              </p>
            )}
          </div>
          <div className="grid gap-4 sm:grid-cols-2">
            <div className="space-y-2">
              <Label htmlFor="lab-category">Category</Label>
              <Input
                id="lab-category"
                placeholder="Hematology"
                {...form.register("category", { setValueAs: emptyToNull })}
              />
            </div>
            <div className="space-y-2">
              <Label htmlFor="lab-sample">Sample type</Label>
              <Input
                id="lab-sample"
                placeholder="Blood"
                {...form.register("sampleType", { setValueAs: emptyToNull })}
              />
            </div>
          </div>
          <div className="grid gap-4 sm:grid-cols-2">
            {canSetPrice && (
              <div className="space-y-2">
                <Label>Price</Label>
                <Controller
                  control={form.control}
                  name="pricePaise"
                  render={({ field }) => (
                    <ControlledMoneyInput
                      value={field.value ?? 0}
                      onChange={field.onChange}
                    />
                  )}
                />
              </div>
            )}
            <div className="space-y-2">
              <Label htmlFor="lab-unit">Unit</Label>
              <Input
                id="lab-unit"
                placeholder="g/dL"
                {...form.register("unit", { setValueAs: emptyToNull })}
              />
            </div>
          </div>
          <div className="space-y-2">
            <Label htmlFor="lab-range">Reference range</Label>
            <Input
              id="lab-range"
              placeholder="12-16"
              {...form.register("referenceRange", { setValueAs: emptyToNull })}
            />
          </div>
          {test && (
            <div className="flex items-center gap-2">
              <Checkbox
                id="lab-active"
                checked={form.watch("active")}
                onCheckedChange={(checked) => form.setValue("active", checked === true)}
              />
              <Label htmlFor="lab-active">Available for new orders</Label>
            </div>
          )}
          <DialogFooter>
            <Button type="button" variant="outline" onClick={() => handleOpenChange(false)}>
              Cancel
            </Button>
            <Button type="submit" loading={create.isPending || update.isPending}>
              {create.isPending || update.isPending ? "Saving…" : "Save test"}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
