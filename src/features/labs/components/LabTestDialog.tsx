import { useEffect, useState } from "react";
import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { Plus } from "lucide-react";
import { toast } from "sonner";

import { useAuth } from "@/features/auth/providers/AuthProvider";
import { Button } from "@/shared/components/ui/button";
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
import { useCreateLabTest, useUpdateLabTest } from "../hooks/useLabs";
import { emptyTestForm, formToPayload, testToForm } from "../lib/lab-test-form";
import { updateLabTestSchema, type LabTest, type UpdateLabTestInput } from "../schemas/labSchema";
import { BasicTestFields } from "./test-editor/BasicTestFields";
import { RangesSection } from "./test-editor/RangesSection";
import { TestTypePanel } from "./test-editor/TestTypePanel";
import { TestVialsEditor } from "@/features/vials/components/TestVialsEditor";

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
  const [showRanges, setShowRanges] = useState(false);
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
    setShowRanges(Boolean(test));
  }, [open, test, form]);
  const results = test?.resultCount ?? 0;
  const codeLock = results > 0
    ? `${results} results already use this code, and formulas read it. The code can no longer change.`
    : null;
  const typeLock = results > 0
    ? `Locked: ${results} existing results were recorded as this type.`
    : null;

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
        <DialogContent size="wizard" {...guard.contentProps}>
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
              <div className="grid gap-6 lg:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]">
                <BasicTestFields form={form} canSetPrice={canSetPrice} codeLock={codeLock} />
                <TestTypePanel
                  form={form}
                  calculated={calculated}
                  onCalculatedChange={setCalculated}
                  typeLock={typeLock}
                  showActive={Boolean(test)}
                />
              </div>
              <RangesSection
                control={form.control}
                numeric={resultType === "numeric"}
                open={showRanges}
                onToggle={() => setShowRanges((v) => !v)}
                title={test ? "Reference ranges" : "Add reference ranges now?"}
              />
              {test && <TestVialsEditor labTestId={test.id} />}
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
