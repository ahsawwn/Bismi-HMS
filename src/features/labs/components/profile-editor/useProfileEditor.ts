import { useEffect, useMemo, useState } from "react";
import { zodResolver } from "@hookform/resolvers/zod";
import { useForm } from "react-hook-form";
import { toast } from "sonner";

import { useAuth } from "@/features/auth/providers/AuthProvider";
import { usePermissions } from "@/features/auth/hooks/usePermissions";
import { useCreateLabProfile, useLabProfiles, useLabTests, useUpdateLabProfile } from "../../hooks/useLabs";
import {
  duplicateProfileForm,
  emptyProfileForm,
  formToProfilePayload,
  profileToForm,
  suggestBundlePrice,
} from "../../lib/lab-profile-form";
import { updateLabProfileSchema, type LabProfile, type UpdateLabProfileInput } from "../../schemas/labSchema";

/** Common panels, in the order offered by "Start from template". Resolved
 *  against whichever of these codes the catalog actually has seeded. */
const TEMPLATE_CODES: { code: string; label: string }[] = [
  { code: "CBC", label: "CBC" },
  { code: "LFT", label: "LFT" },
  { code: "RFT", label: "RFT" },
  { code: "LIPID", label: "Lipid Profile" },
  { code: "TFT", label: "TFT" },
  { code: "URINE-CE", label: "Urine C/E" },
  { code: "DIAB", label: "Diabetes Panel" },
];

/** Form state, live bundle sum and the save flow (price > 0, confirm when above the sum).
 *  `duplicateFrom`, when set, seeds the form from an existing profile as a
 *  starting point but always saves as a brand-new profile (never an update),
 *  even though `profile` itself is undefined in that mode. */
export function useProfileEditor(
  profile: LabProfile | undefined,
  controlledOpen: boolean | undefined,
  controlledOnOpenChange: ((open: boolean) => void) | undefined,
  duplicateFrom?: LabProfile,
) {
  const [internalOpen, setInternalOpen] = useState(false);
  const open = controlledOpen ?? internalOpen;
  const { canViewBilling } = usePermissions();
  const { user } = useAuth();
  const canSetPrice = user?.role === "admin";
  const { data: tests = [] } = useLabTests();
  const { data: allProfiles = [] } = useLabProfiles();
  const create = useCreateLabProfile();
  const update = useUpdateLabProfile();
  const form = useForm<UpdateLabProfileInput>({
    resolver: zodResolver(updateLabProfileSchema),
    defaultValues: emptyProfileForm,
  });

  useEffect(() => {
    if (!open) return;
    if (duplicateFrom) form.reset(duplicateProfileForm(duplicateFrom));
    else form.reset(profile ? profileToForm(profile) : emptyProfileForm);
  }, [open, profile, duplicateFrom, form]);

  const testIds = form.watch("testIds");
  const testsSumPaise = useMemo(() => {
    const selected = new Set(testIds);
    return tests.reduce((sum, test) => sum + (selected.has(test.id) ? (test.pricePaise ?? 0) : 0), 0);
  }, [tests, testIds]);

  // Fast new-profile flow: suggest a bundle price (80% of the tests' sum)
  // the moment tests are picked, but only while creating and only until the
  // admin sets a price themselves.
  useEffect(() => {
    if (!open || profile || !canSetPrice || form.formState.dirtyFields.pricePaise) return;
    if (testsSumPaise > 0) form.setValue("pricePaise", suggestBundlePrice(testsSumPaise));
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [testsSumPaise, open, profile, canSetPrice]);

  const templates = useMemo(
    () =>
      TEMPLATE_CODES.map(({ code, label }) => ({ code, label, profile: allProfiles.find((p) => p.code === code) }))
        .filter((t): t is typeof t & { profile: LabProfile } => Boolean(t.profile)),
    [allProfiles],
  );

  function startFromTemplate(code: string) {
    const template = templates.find((t) => t.code === code);
    if (!template) return;
    form.reset({ ...duplicateProfileForm(template.profile), name: template.profile.name });
  }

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
  const [priceError, setPriceError] = useState<string | null>(null);
  const [pending, setPending] = useState<UpdateLabProfileInput | null>(null);

  const onSubmit = form.handleSubmit((values) => {
    if (canSetPrice && values.pricePaise <= 0) {
      setPriceError("Set a bundle price above zero");
      return;
    }
    setPriceError(null);
    if (canSetPrice && values.pricePaise > testsSumPaise) setPending(values);
    else save(values);
  });

  function save(values: UpdateLabProfileInput) {
    const fields = formToProfilePayload(values, canSetPrice);
    if (profile && !duplicateFrom) {
      update.mutate(
        { id: profile.id, input: { ...fields, active: values.active } },
        callbacks("Lab profile updated"),
      );
    } else {
      create.mutate(fields, callbacks(duplicateFrom ? "Lab profile duplicated" : "Lab profile added"));
    }
  }

  const saving = create.isPending || update.isPending;

  return {
    open, handleOpenChange, form, tests, testIds, testsSumPaise, canSetPrice, canViewBilling,
    create, update, onSubmit, save, priceError, pending, setPending, saving,
    templates, startFromTemplate,
  };
}
