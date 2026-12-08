import { useState } from "react";
import { FlaskConical } from "lucide-react";
import { toast } from "sonner";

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
  DialogTrigger,
} from "@/shared/components/ui/dialog";
import { FormErrorBanner } from "@/shared/components/ui/form";
import { Label } from "@/shared/components/ui/label";
import { Textarea } from "@/shared/components/ui/textarea";
import { useGuardedClose } from "@/shared/hooks/useGuardedClose";
import { useCreateLabOrder, useLabProfiles, useLabTests } from "../hooks/useLabs";
import { LabTestBrowser } from "./test-browser/LabTestBrowser";
import { OrderSummaryPanel } from "./test-browser/OrderSummaryPanel";
import { SelectionChips } from "./test-browser/SelectionChips";
import { useTestSelection, type SelectionValue } from "./test-browser/useTestSelection";

const EMPTY: SelectionValue = { testIds: [], profileIds: [] };

/**
 * Lab ordering from a visit for clinical roles (the doctor's consult). Desk
 * roles use the full Order Lab Tests screen instead. Same grouped list.
 */
export function NewLabOrderDialog({ visitId, readOnly = false }: { visitId: number; readOnly?: boolean }) {
  const [open, setOpen] = useState(false);
  const [value, setValue] = useState<SelectionValue>(EMPTY);
  const [notes, setNotes] = useState("");
  const { canViewBilling } = usePermissions();
  const tests = useLabTests();
  const profiles = useLabProfiles();
  const create = useCreateLabOrder();
  const selection = useTestSelection(tests.data, profiles.data, value, setValue);
  const dirty = selection.count > 0 || notes.trim().length > 0;

  function close() {
    setOpen(false);
    setValue(EMPTY);
    setNotes("");
    create.reset();
  }
  const guard = useGuardedClose(dirty, close);

  function submit(event: React.FormEvent) {
    event.preventDefault();
    create.mutate(
      { visitId, testIds: value.testIds, profileIds: value.profileIds, notes: notes.trim() || null },
      {
        onSuccess: () => {
          toast.success(canViewBilling ? "Lab order placed — charges added as unpaid" : "Lab order placed");
          close();
        },
        onError: (error) => toast.error(error.message),
      },
    );
  }

  return (
    <Dialog open={open} onOpenChange={(next) => (next ? setOpen(true) : guard.requestClose())}>
      <DialogTrigger asChild>
        <Button size="sm" variant="outline" disabled={readOnly}>
          <FlaskConical /> Order lab tests
        </Button>
      </DialogTrigger>
      <DialogContent size="complex" preventClose={create.isPending} {...guard.contentProps}>
        <DialogHeader>
          <DialogTitle>Order lab tests</DialogTitle>
          <DialogDescription>Search or browse by category, then add tests or whole profiles.</DialogDescription>
        </DialogHeader>
        <form onSubmit={submit}>
          <DialogBody>
            <FormErrorBanner mutation={create} />
            <div className="grid gap-4 md:grid-cols-[minmax(0,1fr)_16rem]">
              <LabTestBrowser
                tests={tests.data}
                profiles={profiles.data}
                loading={tests.isPending || profiles.isPending}
                selection={selection}
                showPrices={canViewBilling}
                listClassName="max-h-[45vh]"
              />
              <div className="space-y-3">
                <OrderSummaryPanel selection={selection} showPrices={canViewBilling} />
                <SelectionChips tests={tests.data} profiles={profiles.data} selection={selection} showPrices={canViewBilling} />
                <div className="grid gap-1.5">
                  <Label htmlFor="lab-order-notes">Notes</Label>
                  <Textarea id="lab-order-notes" value={notes} onChange={(e) => setNotes(e.target.value)} />
                </div>
              </div>
            </div>
          </DialogBody>
          <DialogFooter>
            <Button type="button" variant="outline" onClick={guard.requestClose}>Cancel</Button>
            <Button type="submit" disabled={create.isPending || selection.count === 0}>
              {create.isPending ? "Saving…" : "Place order"}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
      {guard.confirm}
    </Dialog>
  );
}
