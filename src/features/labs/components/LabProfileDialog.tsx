import { useEffect, useMemo, useState } from "react";
import { zodResolver } from "@hookform/resolvers/zod";
import { useForm } from "react-hook-form";
import { Layers3 } from "lucide-react";
import { toast } from "sonner";

import { useAuth } from "@/features/auth/providers/AuthProvider";
import { usePermissions } from "@/features/auth/hooks/usePermissions";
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
import { useCreateLabProfile, useLabTests, useUpdateLabProfile } from "../hooks/useLabs";
import { emptyProfileForm, formToProfilePayload, profileToForm } from "../lib/lab-profile-form";
import { updateLabProfileSchema, type LabProfile, type UpdateLabProfileInput } from "../schemas/labSchema";
import { ProfileBasicFields } from "./profile-editor/ProfileBasicFields";
import { ProfilePricing } from "./profile-editor/ProfilePricing";
import { ProfileTestPicker } from "./profile-editor/ProfileTestPicker";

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
  const { canViewBilling } = usePermissions();
  const { user } = useAuth();
  const canSetPrice = user?.role === "admin";
  const { data: tests = [] } = useLabTests();
  const create = useCreateLabProfile();
  const update = useUpdateLabProfile();
  const form = useForm<UpdateLabProfileInput>({
    resolver: zodResolver(updateLabProfileSchema),
    defaultValues: emptyProfileForm,
  });

  useEffect(() => {
    if (open) form.reset(profile ? profileToForm(profile) : emptyProfileForm);
  }, [open, profile, form]);

  const testIds = form.watch("testIds");
  const testsSumPaise = useMemo(() => {
    const selected = new Set(testIds);
    return tests.reduce((sum, test) => sum + (selected.has(test.id) ? (test.pricePaise ?? 0) : 0), 0);
  }, [tests, testIds]);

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
    const fields = formToProfilePayload(values, canSetPrice);
    if (profile) {
      update.mutate(
        { id: profile.id, input: { ...fields, active: values.active } },
        callbacks("Lab profile updated"),
      );
    } else {
      create.mutate(fields, callbacks("Lab profile added"));
    }
  });

  const saving = create.isPending || update.isPending;

  const guard = useDirtyGuard(form, () => handleOpenChange(false));

  return (
    <>
      <Dialog open={open} onOpenChange={(next) => (next ? handleOpenChange(true) : guard.requestClose())}>
        {controlledOpen === undefined && (
          <DialogTrigger asChild>
            <Button size="sm" variant={profile ? "ghost" : "default"}>
              {profile ? "Edit" : <><Layers3 /> New profile</>}
            </Button>
          </DialogTrigger>
        )}
        <DialogContent {...guard.contentProps}>
          <DialogHeader>
            <DialogTitle>{profile ? "Edit lab profile" : "Add lab profile"}</DialogTitle>
            <DialogDescription>
              A profile bundles several tests so they can be ordered together.
            </DialogDescription>
          </DialogHeader>
          <form onSubmit={onSubmit}>
            <DialogBody className="space-y-5">
              <FormErrorBanner mutation={[create, update]} />
              <ProfileBasicFields form={form} />
              <ProfileTestPicker
                tests={tests}
                selectedIds={testIds}
                onChange={(ids) => form.setValue("testIds", ids, { shouldValidate: form.formState.isSubmitted })}
                showPrices={canViewBilling}
                error={Boolean(form.formState.errors.testIds)}
              />
              {canViewBilling && (
                <ProfilePricing
                  testsSumPaise={testsSumPaise}
                  pricePaise={form.watch("pricePaise")}
                  onPriceChange={(paise) => form.setValue("pricePaise", paise)}
                  canSetPrice={canSetPrice}
                />
              )}
              {profile && (
                <div className="flex items-center gap-2">
                  <Checkbox
                    id="profile-active"
                    checked={form.watch("active")}
                    onCheckedChange={(checked) => form.setValue("active", checked === true)}
                  />
                  <Label htmlFor="profile-active">Available for new orders</Label>
                </div>
              )}
            </DialogBody>
            <DialogFooter>
              <Button type="button" variant="outline" onClick={guard.requestClose}>
                Cancel
              </Button>
              <Button type="submit" loading={saving}>
                {saving ? "Saving…" : "Save profile"}
              </Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}
