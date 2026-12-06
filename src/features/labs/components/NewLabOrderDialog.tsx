import { useEffect, useState } from "react";
import { zodResolver } from "@hookform/resolvers/zod";
import { Controller, useForm } from "react-hook-form";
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
import { useDirtyGuard } from "@/shared/hooks/useDirtyGuard";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/shared/components/ui/tabs";
import { Textarea } from "@/shared/components/ui/textarea";
import { useCreateLabOrder, useLabProfiles, useLabTests } from "../hooks/useLabs";
import { createLabOrderSchema, type CreateLabOrderInput } from "../schemas/labSchema";
import { useOrderSelection } from "./order-dialog/useOrderSelection";
import { OrderTotal } from "./order-dialog/OrderTotal";
import { ProfilesTab } from "./order-dialog/ProfilesTab";
import { TestsTab } from "./order-dialog/TestsTab";
import { FormMessage, FormErrorBanner } from "@/shared/components/ui/form";

export function NewLabOrderDialog({ visitId, readOnly = false }: { visitId: number; readOnly?: boolean }) {
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState("");
  const { canViewBilling } = usePermissions();
  const tests = useLabTests();
  const profiles = useLabProfiles();
  const create = useCreateLabOrder();
  const empty = { visitId, testIds: [], profileIds: [], notes: null };
  const form = useForm<CreateLabOrderInput>({ resolver: zodResolver(createLabOrderSchema), defaultValues: empty });

  useEffect(() => {
    if (open) {
      form.reset({ visitId, testIds: [], profileIds: [], notes: null });
      setQuery("");
    }
  }, [open, visitId, form]);

  const selectedTests = form.watch("testIds") ?? [];
  const selectedProfiles = form.watch("profileIds") ?? [];
  const { availableTests, availableProfiles, coveredIds, totals, extraTests, count } = useOrderSelection(
    tests.data,
    profiles.data,
    query,
    selectedProfiles,
    selectedTests,
  );

  function toggle(field: "testIds" | "profileIds", id: number, checked: boolean) {
    const current = form.getValues(field) ?? [];
    const next = checked ? [...current, id] : current.filter((value) => value !== id);
    form.setValue(field, next, { shouldValidate: true });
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
    }),
  );
  const error = form.formState.errors.testIds?.message ?? form.formState.errors.profileIds?.message;

  const guard = useDirtyGuard(form, () => handleOpenChange(false));

  return (
    <>
      <Dialog open={open} onOpenChange={(next) => (next ? handleOpenChange(true) : guard.requestClose())}>
        <DialogTrigger asChild>
          <Button size="sm" variant="outline" disabled={readOnly}>
            <FlaskConical /> Order lab tests
          </Button>
        </DialogTrigger>
        <DialogContent size="sm" {...guard.contentProps}>
          <DialogHeader>
            <DialogTitle>Order lab tests</DialogTitle>
            <DialogDescription>
              {canViewBilling
                ? "Each profile adds one bundle charge; each extra test adds its own unpaid charge."
                : "Pick profiles or individual tests for this visit."}
            </DialogDescription>
          </DialogHeader>
          <form onSubmit={onSubmit}>
            <DialogBody>
              <FormErrorBanner mutation={create} />
              <Input placeholder="Search tests or profiles…" value={query} onChange={(e) => setQuery(e.target.value)} />
              <Tabs defaultValue="profiles">
                <TabsList>
                  <TabsTrigger value="profiles">Profiles ({selectedProfiles.length})</TabsTrigger>
                  <TabsTrigger value="tests">Tests ({extraTests})</TabsTrigger>
                </TabsList>
                <TabsContent value="profiles">
                  <ProfilesTab
                    profiles={availableProfiles}
                    selectedIds={selectedProfiles}
                    onToggle={(id, checked) => toggle("profileIds", id, checked)}
                    showPrices={canViewBilling}
                  />
                </TabsContent>
                <TabsContent value="tests">
                  <TestsTab
                    tests={availableTests}
                    loading={tests.isLoading}
                    selectedIds={selectedTests}
                    coveredIds={coveredIds}
                    onToggle={(id, checked) => toggle("testIds", id, checked)}
                    showPrices={canViewBilling}
                  />
                </TabsContent>
              </Tabs>
              {error && <FormMessage>{error}</FormMessage>}
              <div className="grid gap-1.5">
                <Label htmlFor="lab-order-notes">Notes</Label>
                <Controller
                  control={form.control}
                  name="notes"
                  render={({ field }) => (
                    <Textarea id="lab-order-notes" value={field.value ?? ""} onChange={(e) => field.onChange(e.target.value || null)} />
                  )}
                />
              </div>
              <div className="space-y-1 rounded-md bg-muted p-3 text-sm">
                <p>{count} item{count === 1 ? "" : "s"} selected</p>
                {canViewBilling && <OrderTotal totals={totals} />}
              </div>
            </DialogBody>
            <DialogFooter>
              <Button type="button" variant="outline" onClick={guard.requestClose}>Cancel</Button>
              <Button type="submit" disabled={create.isPending || count === 0}>
                {create.isPending ? "Saving…" : "Place order"}
              </Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}
