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
import { Label } from "@/shared/components/ui/label";
import { useCreateLabTest, useUpdateLabTest } from "../hooks/useLabs";
import { emptyTestForm, formToPayload, testToForm } from "../lib/lab-test-form";
import { updateLabTestSchema, type LabTest, type UpdateLabTestInput } from "../schemas/labSchema";
import { BasicTestFields } from "./test-editor/BasicTestFields";
import { FormulaField } from "./test-editor/FormulaField";
import { RangesEditor } from "./test-editor/RangesEditor";
import { ResultTypeField } from "./test-editor/ResultTypeField";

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
  const [calculated, setCalculated] = useState(false);
  const { user } = useAuth();
  const canSetPrice = user?.role === "admin";
  const create = useCreateLabTest();
  const update = useUpdateLabTest();
  const form = useForm<UpdateLabTestInput>({
    resolver: zodResolver(updateLabTestSchema),
    defaultValues: emptyTestForm,
  });

  useEffect(() => {
    if (!open) return;
    form.reset(test ? testToForm(test) : emptyTestForm);
    setCalculated(Boolean(test?.formula));
  }, [open, test, form]);

  function handleOpenChange(next: boolean) {
    if (controlledOnOpenChange) controlledOnOpenChange(next);
    else setInternalOpen(next);
    if (!next) {
      create.reset();
      update.reset();
    }
  }

  const callbacks = (message: string) => ({
    onSuccess: () => {
      toast.success(message);
      handleOpenChange(false);
    },
    onError: (error: Error) => toast.error(error.message),
  });

  const onSubmit = form.handleSubmit((values) => {
    const fields = formToPayload(values, calculated, canSetPrice);
    if (test) {
      update.mutate(
        { id: test.id, input: { ...fields, active: values.active } },
        callbacks("Lab test updated"),
      );
    } else {
      create.mutate(fields, callbacks("Lab test added"));
    }
  });

  const saving = create.isPending || update.isPending;
  const resultType = form.watch("resultType");

  const guard = useDirtyGuard(form, () => handleOpenChange(false));

  return (
    <>
      <Dialog open={open} onOpenChange={(next) => (next ? handleOpenChange(true) : guard.requestClose())}>
        {controlledOpen === undefined && (
          <DialogTrigger asChild>
            <Button size="sm" variant={test ? "ghost" : "default"}>
              {test ? "Edit" : <><Plus /> New test</>}
            </Button>
          </DialogTrigger>
        )}
        <DialogContent size="complex" {...guard.contentProps}>
          <DialogHeader>
            <DialogTitle>{test ? "Edit lab test" : "Add lab test"}</DialogTitle>
            <DialogDescription>
              {canSetPrice
                ? "Prices are charged as unpaid lab charges when an order is placed."
                : "Test details used when an order is placed. Prices are set by an administrator."}
            </DialogDescription>
          </DialogHeader>
          <form onSubmit={onSubmit}>
            <DialogBody className="space-y-5">
              <FormErrorBanner mutation={[create, update]} />
              <BasicTestFields form={form} canSetPrice={canSetPrice} />
              <Controller
                control={form.control}
                name="resultType"
                render={({ field }) => <ResultTypeField value={field.value} onChange={field.onChange} />}
              />
              {resultType === "numeric" && (
                <FormulaField
                  calculated={calculated}
                  onCalculatedChange={setCalculated}
                  formula={form.watch("formula")}
                  onFormulaChange={(value) => form.setValue("formula", value || null)}
                  ownCode={form.watch("code")}
                />
              )}
              <RangesEditor control={form.control} numeric={resultType === "numeric"} />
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
            </DialogBody>
            <DialogFooter>
              <Button type="button" variant="outline" onClick={guard.requestClose}>
                Cancel
              </Button>
              <Button type="submit" loading={saving}>
                {saving ? "Saving…" : "Save test"}
              </Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}
