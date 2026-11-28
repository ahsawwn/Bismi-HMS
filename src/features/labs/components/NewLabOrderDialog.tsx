import { useEffect, useMemo, useState } from "react";
import { zodResolver } from "@hookform/resolvers/zod";
import { Controller, useForm } from "react-hook-form";
import { FlaskConical, Layers3 } from "lucide-react";
import { toast } from "sonner";

import { usePermissions } from "@/features/auth/hooks/usePermissions";
import { Badge } from "@/shared/components/ui/badge";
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
import { useCreateLabOrder, useLabProfiles, useLabTests } from "../hooks/useLabs";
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
  const profiles = useLabProfiles();
  const create = useCreateLabOrder();
  const form = useForm<CreateLabOrderInput>({
    resolver: zodResolver(createLabOrderSchema),
    defaultValues: { visitId, testIds: [], profileIds: [], notes: null },
  });

  useEffect(() => {
    if (open) {
      form.reset({ visitId, testIds: [], profileIds: [], notes: null });
      setQuery("");
    }
  }, [open, visitId, form]);

  const selectedTests = form.watch("testIds") ?? [];
  const selectedProfiles = form.watch("profileIds") ?? [];
  const normalizedQuery = query.trim().toLowerCase();

  const availableTests = useMemo(
    () =>
      (tests.data ?? [])
        .filter((test) => test.active && test.name.toLowerCase().includes(normalizedQuery))
        .sort((a, b) => a.name.localeCompare(b.name)),
    [tests.data, normalizedQuery]
  );
  const availableProfiles = useMemo(
    () =>
      (profiles.data ?? [])
        .filter(
          (profile) =>
            profile.active &&
            (profile.name.toLowerCase().includes(normalizedQuery) ||
              profile.description?.toLowerCase().includes(normalizedQuery))
        )
        .sort((a, b) => a.name.localeCompare(b.name)),
    [profiles.data, normalizedQuery]
  );

  const totalPaise = useMemo(() => {
    if (!canViewBilling) return 0;
    const ids = new Set(selectedTests);
    for (const profileId of selectedProfiles) {
      const profile = profiles.data?.find((item) => item.id === profileId);
      profile?.testIds.forEach((id) => ids.add(id));
    }
    return (tests.data ?? [])
      .filter((test) => ids.has(test.id))
      .reduce((sum, test) => sum + (test.pricePaise ?? 0), 0);
  }, [canViewBilling, selectedTests, selectedProfiles, profiles.data, tests.data]);

  function toggle(field: "testIds" | "profileIds", id: number, checked: boolean) {
    const current = form.watch(field) ?? [];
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
        toast.success(
          canViewBilling
            ? "Lab order placed — charges added as unpaid"
            : "Lab order placed"
        );
        handleOpenChange(false);
      },
      onError: (error) => toast.error(error.message),
    })
  );

  const count = selectedTests.length + selectedProfiles.length;
  const disabled = create.isPending || count === 0;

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
              ? "Choose a profile or individual tests. Each test adds an unpaid lab charge to this visit."
              : "Choose a profile or individual tests for this visit."}
          </DialogDescription>
        </DialogHeader>
        <form onSubmit={onSubmit} className="space-y-4">
          <Input
            value={query}
            onChange={(event) => setQuery(event.target.value)}
            placeholder="Filter profiles and tests…"
          />

          {availableProfiles.length > 0 && (
            <div className="space-y-2">
              <p className="flex items-center gap-2 text-xs font-semibold text-muted-foreground uppercase">
                <Layers3 className="size-3.5" /> Profiles
              </p>
              <div className="max-h-48 space-y-1 overflow-y-auto rounded-md border p-2">
                {availableProfiles.map((profile) => (
                  <label
                    key={profile.id}
                    htmlFor={`lab-profile-${profile.id}`}
                    className="flex cursor-pointer items-center gap-3 rounded-md px-2 py-2 hover:bg-accent"
                  >
                    <Checkbox
                      id={`lab-profile-${profile.id}`}
                      checked={selectedProfiles.includes(profile.id)}
                      onCheckedChange={(checked) =>
                        toggle("profileIds", profile.id, checked === true)
                      }
                    />
                    <span className="min-w-0 flex-1">
                      <span className="block text-sm font-medium">{profile.name}</span>
                      <span className="block truncate text-xs text-muted-foreground">
                        {profile.description ||
                          `${profile.testCount} test${profile.testCount === 1 ? "" : "s"}`}
                      </span>
                    </span>
                    <Badge variant="secondary" className="shrink-0">
                      {profile.testCount} tests
                    </Badge>
                    {canViewBilling && profile.pricePaise !== undefined && profile.pricePaise !== null && (
                      <span className="shrink-0 text-sm tabular-nums">
                        {formatMoney(profile.pricePaise)}
                      </span>
                    )}
                  </label>
                ))}
              </div>
            </div>
          )}

          <div className="space-y-2">
            <p className="text-xs font-semibold text-muted-foreground uppercase">Individual tests</p>
            <div className="max-h-64 space-y-1 overflow-y-auto rounded-md border p-2">
              {tests.isPending && (
                <p className="py-4 text-center text-sm text-muted-foreground">Loading tests…</p>
              )}
              {!tests.isPending && availableTests.length === 0 && (
                <p className="py-4 text-center text-sm text-muted-foreground">
                  No active tests found. Add tests from the Labs page.
                </p>
              )}
              {availableTests.map((test) => (
                <label
                  key={test.id}
                  htmlFor={`lab-test-${test.id}`}
                  className="flex cursor-pointer items-center gap-3 rounded-md px-2 py-2 hover:bg-accent"
                >
                  <Checkbox
                    id={`lab-test-${test.id}`}
                    checked={selectedTests.includes(test.id)}
                    onCheckedChange={(checked) => toggle("testIds", test.id, checked === true)}
                  />
                  <span className="min-w-0 flex-1">
                    <span className="block text-sm font-medium">{test.name}</span>
                    <span className="block text-xs text-muted-foreground">
                      {[test.category, test.sampleType].filter(Boolean).join(" · ") || "General"}
                    </span>
                  </span>
                  {canViewBilling && test.pricePaise !== undefined && test.pricePaise !== null && (
                    <span className="text-sm tabular-nums">{formatMoney(test.pricePaise)}</span>
                  )}
                </label>
              ))}
            </div>
          </div>

          {(form.formState.errors.testIds || form.formState.errors.profileIds) && (
            <p role="alert" className="mt-1.5 text-sm text-destructive">
              Select at least one test or profile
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
            <span>
              {count} selected
              {selectedProfiles.length > 0 &&
                ` · ${selectedProfiles.length} profile${selectedProfiles.length === 1 ? "" : "s"}`}
            </span>
            {canViewBilling && (
              <span className="font-medium tabular-nums">{formatMoney(totalPaise)}</span>
            )}
          </div>
          <DialogFooter>
            <Button type="button" variant="outline" onClick={() => handleOpenChange(false)}>
              Cancel
            </Button>
            <Button type="submit" disabled={disabled}>
              {create.isPending ? "Saving…" : "Place order"}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
