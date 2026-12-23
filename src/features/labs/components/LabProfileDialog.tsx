import { Layers3 } from "lucide-react";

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
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import type { LabProfile } from "../schemas/labSchema";
import { ProfileBasicFields } from "./profile-editor/ProfileBasicFields";
import { CostlyBundleConfirm } from "./profile-editor/CostlyBundleConfirm";
import { ProfilePricing } from "./profile-editor/ProfilePricing";
import { ProfileTestPicker } from "./profile-editor/ProfileTestPicker";
import { useProfileEditor } from "./profile-editor/useProfileEditor";

export function LabProfileDialog({
  profile,
  duplicateFrom,
  open: controlledOpen,
  onOpenChange: controlledOnOpenChange,
}: {
  profile?: LabProfile;
  /** Opens in "add" mode, seeded from this profile's tests/price as a starting point. */
  duplicateFrom?: LabProfile;
  open?: boolean;
  onOpenChange?: (open: boolean) => void;
}) {
  const {
    open, handleOpenChange, form, tests, testIds, testsSumPaise, canSetPrice, canViewBilling,
    create, update, onSubmit, save, priceError, pending, setPending, saving,
    templates, startFromTemplate,
  } = useProfileEditor(profile, controlledOpen, controlledOnOpenChange, duplicateFrom);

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
        <DialogContent size="complex" {...guard.contentProps}>
          <DialogHeader>
            <DialogTitle>
              {profile ? "Edit lab profile" : duplicateFrom ? `Duplicate "${duplicateFrom.name}"` : "Add lab profile"}
            </DialogTitle>
            <DialogDescription>
              Bundles two or more tests into one order line with a single bundle charge.
            </DialogDescription>
          </DialogHeader>
          <form onSubmit={onSubmit}>
            <DialogBody className="space-y-5">
              <FormErrorBanner mutation={[create, update]} />
              {!profile && !duplicateFrom && templates.length > 0 && (
                <div className="grid gap-1.5 sm:max-w-72">
                  <Label htmlFor="profile-template">Start from a template</Label>
                  <Select onValueChange={startFromTemplate}>
                    <SelectTrigger id="profile-template"><SelectValue placeholder="Pick a common panel…" /></SelectTrigger>
                    <SelectContent>
                      {templates.map(({ code, label }) => <SelectItem key={code} value={code}>{label}</SelectItem>)}
                    </SelectContent>
                  </Select>
                </div>
              )}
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
                  onPriceChange={(paise) => form.setValue("pricePaise", paise, { shouldDirty: true })}
                  canSetPrice={canSetPrice}
                  error={priceError}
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
      <CostlyBundleConfirm
        open={pending !== null}
        sumPaise={testsSumPaise}
        pricePaise={pending?.pricePaise ?? 0}
        onCancel={() => setPending(null)}
        onConfirm={() => {
          if (pending) save(pending);
          setPending(null);
        }}
      />
    </>
  );
}
