import { useEffect, useMemo, useState } from "react";
import { zodResolver } from "@hookform/resolvers/zod";
import { Controller, useForm } from "react-hook-form";
import { FlaskConical } from "lucide-react";
import { toast } from "sonner";

import { usePermissions } from "@/features/auth/hooks/usePermissions";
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
import { Textarea } from "@/shared/components/ui/textarea";
import { formatMoney } from "@/shared/lib/utils";
import { useCreateLabOrder, useLabTests } from "../hooks/useLabs";
import {
  createLabOrderSchema,
  type CreateLabOrderInput,
} from "../schemas/labSchema";

export function NewLabOrderDialog({
  visitId,
  readOnly = false,
}: {
  visitId: number;
  readOnly?: boolean;
}) {
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState("");
  const { canViewBilling } = usePermissions();
  const tests = useLabTests();
  const create = useCreateLabOrder();
  const form = useForm<CreateLabOrderInput>({
    resolver: zodResolver(createLabOrderSchema),
    defaultValues: { visitId, testIds: [], notes: null },
  });

  useEffect(() => {
    if (open) {
      form.reset({ visitId, testIds: [], notes: null });
      setQuery("");
    }
  }, [open, visitId, form]);

  const selected = form.watch("testIds");
  const available = useMemo(
    () =>
      (tests.data ?? [])
        .filter((test) => test.active)
        .filter((test) => test.name.toLowerCase().includes(query.trim().toLowerCase())),
    [tests.data, query]
  );
  const total = useMemo(
    () =>
      (tests.data ?? [])
        .filter((test) => selected.includes(test.id))
        .reduce((sum, test) => sum + test.pricePaise, 0),
    [tests.data, selected]
  );

  function toggle(id: number, checked: boolean) {
    const next = checked ? [...selected, id] : selected.filter((value) => value !== id);
    form.setValue("testIds", next, { shouldValidate: true });
  }

  function handleOpenChange(next: boolean) {
    setOpen(next);
    if (!next) create.reset();
  }

  const onSubmit = form.handleSubmit((values) =>
    create.mutate(values, {
      onSuccess: () => {
        toast.success(canViewBilling ? "Lab order placed — charges added as unpaid" : "Lab order placed");
        handleOpenChange(false);
      },
      onError: (error) => toast.error(error.message),
    })
  );

  return (
    <Dialog open={open} onOpenChange={handleOpenChange}>
      <DialogTrigger asChild>
        <Button size="sm" variant="outline" disabled={readOnly}>
          <FlaskConical /> Order lab tests
        </Button>
      </DialogTrigger>
      <DialogContent className="max-h-[90vh] overflow-y-auto">
        <DialogHeader>
          <DialogTitle>Order lab tests</DialogTitle>
          <DialogDescription>
            {canViewBilling
              ? "Each test adds an unpaid lab charge to this visit. Results are recorded separately."
              : "Select tests for this visit. Results are recorded separately."}
          </DialogDescription>
        </DialogHeader>
        <form onSubmit={onSubmit} className="space-y-4">
          <Input
            value={query}
            onChange={(event) => setQuery(event.target.value)}
            placeholder="Filter tests…"
          />
          <div className="max-h-72 space-y-1 overflow-y-auto rounded-md border p-2">
            {tests.isPending && <p className="py-4 text-center text-sm text-muted-foreground">Loading tests…</p>}
            {!tests.isPending && available.length === 0 && (
              <p className="py-4 text-center text-sm text-muted-foreground">
                No active tests found. Add tests from the Labs page.
              </p>
            )}
            {available.map((test) => (
              <label
                key={test.id}
                htmlFor={`lab-test-${test.id}`}
                className="flex cursor-pointer items-center gap-3 rounded-md px-2 py-2 hover:bg-accent"
              >
                <Checkbox
                  id={`lab-test-${test.id}`}
                  checked={selected.includes(test.id)}
                  onCheckedChange={(checked) => toggle(test.id, checked === true)}
                />
                <span className="min-w-0 flex-1">
                  <span className="block text-sm font-medium">{test.name}</span>
                  <span className="block text-xs text-muted-foreground">
                    {[test.category, test.sampleType].filter(Boolean).join(" · ") || "General"}
                  </span>
                </span>
                {canViewBilling && <span className="text-sm tabular-nums">{formatMoney(test.pricePaise)}</span>}
              </label>
            ))}
          </div>
          {form.formState.errors.testIds && (
            <p role="alert" className="text-xs text-destructive">
              Select at least one test
            </p>
          )}
          <div className="space-y-2">
            <Label htmlFor="lab-order-notes">Notes (optional)</Label>
            <Controller
              control={form.control}
              name="notes"
              render={({ field }) => (
                <Textarea
                  id="lab-order-notes"
                  rows={2}
                  value={field.value ?? ""}
                  onChange={(event) => field.onChange(event.target.value || null)}
                />
              )}
            />
          </div>
          <div className="flex items-center justify-between rounded-md bg-muted p-3 text-sm">
            <span>{selected.length} test{selected.length === 1 ? "" : "s"} selected</span>
            {canViewBilling && <span className="font-medium tabular-nums">{formatMoney(total)}</span>}
          </div>
          <DialogFooter>
            <Button type="button" variant="outline" onClick={() => handleOpenChange(false)}>Cancel</Button>
            <Button type="submit" disabled={create.isPending || selected.length === 0}>
              {create.isPending ? "Saving…" : "Place order"}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
