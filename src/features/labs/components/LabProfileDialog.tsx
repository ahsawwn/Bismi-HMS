import { useEffect, useMemo, useState } from "react";
import { zodResolver } from "@hookform/resolvers/zod";
import { Controller, useForm } from "react-hook-form";
import { Layers3 } from "lucide-react";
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
import { useCreateLabProfile, useLabTests, useUpdateLabProfile } from "../hooks/useLabs";
import {
  updateLabProfileSchema,
  type CreateLabProfileInput,
  type LabProfile,
  type UpdateLabProfileInput,
} from "../schemas/labSchema";

const emptyToNull = (value: unknown) => (value === "" ? null : String(value));

export function LabProfileDialog({
  profile,
  open: controlledOpen,
  onOpenChange: controlledOnOpenChange,
}: {
  profile?: LabProfile;
  open?: boolean;
  onOpenChange?: (open: boolean) => void;
}) {
  const [internalOpen, setInternalOpen] = useState(false);
  const open = controlledOpen ?? internalOpen;
  const [query, setQuery] = useState("");
  const { canViewBilling } = usePermissions();
  const tests = useLabTests();
  const create = useCreateLabProfile();
  const update = useUpdateLabProfile();
  const form = useForm<UpdateLabProfileInput>({
    resolver: zodResolver(updateLabProfileSchema),
    defaultValues: {
      name: "",
      description: null,
      category: null,
      sampleType: null,
      testIds: [],
      active: true,
    },
  });

  useEffect(() => {
    if (!open) return;
    setQuery("");
    form.reset(
      profile
        ? {
            name: profile.name,
            description: profile.description,
            category: profile.category,
            sampleType: profile.sampleType,
            testIds: profile.testIds,
            active: profile.active,
          }
        : {
            name: "",
            description: null,
            category: null,
            sampleType: null,
            testIds: [],
            active: true,
          }
    );
  }, [open, profile, form]);

  function handleOpenChange(next: boolean) {
    if (controlledOnOpenChange) controlledOnOpenChange(next);
    else setInternalOpen(next);
    if (!next) {
      create.reset();
      update.reset();
    }
  }

  const selectedIds = form.watch("testIds");
  const normalizedQuery = query.trim().toLowerCase();
  const availableTests = useMemo(
    () =>
      (tests.data ?? [])
        .filter((test) => test.active && test.name.toLowerCase().includes(normalizedQuery))
        .sort((a, b) => a.name.localeCompare(b.name)),
    [tests.data, normalizedQuery]
  );
  const derivedPrice = useMemo(() => {
    if (!canViewBilling) return 0;
    const selected = new Set(selectedIds);
    return (tests.data ?? [])
      .filter((test) => selected.has(test.id))
      .reduce((sum, test) => sum + (test.pricePaise ?? 0), 0);
  }, [canViewBilling, selectedIds, tests.data]);

  function toggle(id: number, checked: boolean) {
    const current = form.watch("testIds");
    form.setValue(
      "testIds",
      checked ? [...current, id] : current.filter((value) => value !== id),
      { shouldValidate: true }
    );
  }

  const onSubmit = form.handleSubmit((values) => {
    const fields: CreateLabProfileInput = {
      name: values.name.trim(),
      description: values.description?.trim() || null,
      category: values.category?.trim() || null,
      sampleType: values.sampleType?.trim() || null,
      testIds: values.testIds,
    };
    if (profile) {
      update.mutate(
        { id: profile.id, input: { ...fields, active: values.active } },
        {
          onSuccess: () => {
            toast.success("Lab profile updated");
            handleOpenChange(false);
          },
          onError: (error) => toast.error(error.message),
        }
      );
    } else {
      create.mutate(fields, {
        onSuccess: () => {
          toast.success("Lab profile added");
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
          <Button size="sm" variant={profile ? "ghost" : "default"}>
            {profile ? "Edit" : <><Layers3 /> New profile</>}
          </Button>
        </DialogTrigger>
      )}
      <DialogContent className="max-h-[90vh] overflow-y-auto">
        <DialogHeader>
          <DialogTitle>{profile ? "Edit lab profile" : "Add lab profile"}</DialogTitle>
          <DialogDescription>
            A profile is a named panel. Ordering it adds every member test as a
            separate line and charge.
          </DialogDescription>
        </DialogHeader>
        <form onSubmit={onSubmit} className="space-y-4">
          <div className="space-y-2">
            <Label htmlFor="profile-name">Name</Label>
            <Input id="profile-name" {...form.register("name")} placeholder="Full blood count" />
            {form.formState.errors.name && (
              <p role="alert" className="mt-1.5 text-sm text-destructive">
                {form.formState.errors.name.message}
              </p>
            )}
          </div>
          <div className="space-y-2">
            <Label htmlFor="profile-description">Description (optional)</Label>
            <Textarea
              id="profile-description"
              rows={2}
              {...form.register("description", { setValueAs: emptyToNull })}
            />
          </div>
          <div className="grid gap-4 sm:grid-cols-2">
            <div className="space-y-2">
              <Label htmlFor="profile-category">Category</Label>
              <Input
                id="profile-category"
                placeholder="Hematology"
                {...form.register("category", { setValueAs: emptyToNull })}
              />
            </div>
            <div className="space-y-2">
              <Label htmlFor="profile-sample">Sample type</Label>
              <Input
                id="profile-sample"
                placeholder="Blood"
                {...form.register("sampleType", { setValueAs: emptyToNull })}
              />
            </div>
          </div>

          <div className="space-y-2">
            <div className="flex items-center justify-between gap-2">
              <Label>Member tests</Label>
              <Badge variant="secondary">{selectedIds.length} selected</Badge>
            </div>
            <Input
              value={query}
              onChange={(event) => setQuery(event.target.value)}
              placeholder="Filter tests…"
            />
            <div className="max-h-64 space-y-1 overflow-y-auto rounded-md border p-2">
              {availableTests.map((test) => (
                <label
                  key={test.id}
                  htmlFor={`profile-test-${test.id}`}
                  className="flex cursor-pointer items-center gap-3 rounded-md px-2 py-2 hover:bg-accent"
                >
                  <Checkbox
                    id={`profile-test-${test.id}`}
                    checked={selectedIds.includes(test.id)}
                    onCheckedChange={(checked) => toggle(test.id, checked === true)}
                  />
                  <span className="min-w-0 flex-1">
                    <span className="block text-sm font-medium">{test.name}</span>
                    <span className="block text-xs text-muted-foreground">
                      {[test.category, test.sampleType].filter(Boolean).join(" · ") || "General"}
                    </span>
                  </span>
                  {canViewBilling && test.pricePaise !== undefined && test.pricePaise !== null && (
                    <span className="shrink-0 text-xs tabular-nums">
                      {formatMoney(test.pricePaise)}
                    </span>
                  )}
                </label>
              ))}
              {availableTests.length === 0 && (
                <p className="py-4 text-center text-sm text-muted-foreground">
                  No active tests found. Add tests first.
                </p>
              )}
            </div>
            {form.formState.errors.testIds && (
              <p role="alert" className="mt-1.5 text-sm text-destructive">
                Select at least one test
              </p>
            )}
          </div>

          {profile && (
            <Controller
              control={form.control}
              name="active"
              render={({ field }) => (
                <div className="flex items-center gap-2">
                  <Checkbox
                    id="profile-active"
                    checked={field.value}
                    onCheckedChange={(checked) => field.onChange(checked === true)}
                  />
                  <Label htmlFor="profile-active">Available for new orders</Label>
                </div>
              )}
            />
          )}

          {canViewBilling && (
            <div className="flex items-center justify-between rounded-md bg-muted p-3 text-sm">
              <span>Profile price (sum of member tests)</span>
              <span className="font-medium tabular-nums">{formatMoney(derivedPrice)}</span>
            </div>
          )}

          <DialogFooter>
            <Button type="button" variant="outline" onClick={() => handleOpenChange(false)}>
              Cancel
            </Button>
            <Button type="submit" loading={create.isPending || update.isPending}>
              {create.isPending || update.isPending ? "Saving…" : "Save profile"}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
