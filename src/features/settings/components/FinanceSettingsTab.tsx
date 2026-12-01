import { zodResolver } from "@hookform/resolvers/zod";
import { useEffect } from "react";
import { useForm } from "react-hook-form";
import { toast } from "sonner";

import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { useSettings, useUpdateSettings } from "../hooks/useSettings";
import { financeFormSchema, type FinanceFormValues } from "../schemas/financeSchema";
import { FinanceField, FinanceToggle } from "./FinanceField";
import { FINANCE_DEFAULTS, financeChanges, financeFromSettings } from "./financeFields";
import { RaastTestQr } from "./RaastTestQr";
import { StickySaveBar } from "./StickySaveBar";

export function FinanceSettingsTab() {
  const settings = useSettings();
  const update = useUpdateSettings();
  const form = useForm<FinanceFormValues>({
    resolver: zodResolver(financeFormSchema),
    mode: "onBlur",
    defaultValues: FINANCE_DEFAULTS,
  });

  useEffect(() => {
    if (settings.data) form.reset(financeFromSettings(settings.data));
  }, [settings.data, form]);

  if (settings.isPending) return <Skeleton className="h-96 w-full rounded-lg" />;
  if (settings.isError) return <p className="text-sm text-destructive">{settings.error.message}</p>;

  const onSubmit = form.handleSubmit((values) =>
    update.mutate(financeChanges(settings.data, values), {
      onSuccess: () => {
        form.reset(values);
        toast.success("Finance settings saved");
      },
      onError: (error) => toast.error(error.message),
    }),
  );
  const { isDirty } = form.formState;

  return (
    <form onSubmit={onSubmit} className="space-y-4">
      <Card>
        <CardHeader>
          <CardTitle>Raast</CardTitle>
          <CardDescription>
            Test this QR with your bank&rsquo;s app before enabling it. Banks differ in the codes
            they accept, and the app never learns whether a payment went through.
          </CardDescription>
        </CardHeader>
        <CardContent className="space-y-4">
          <FinanceToggle form={form} name="raastEnabled" label="Show a Raast QR when collecting" />
          <div className="grid gap-4 sm:grid-cols-2">
            <FinanceField form={form} name="raastMerchantId" label="Merchant ID (IBAN or Raast ID)" max={40} />
            <FinanceField form={form} name="raastMerchantName" label="Merchant name" max={25} />
            <FinanceField form={form} name="raastMerchantCity" label="Merchant city" max={15} />
            <FinanceField form={form} name="raastMcc" label="Merchant category code" max={4} />
          </div>
          <RaastTestQr unsaved={isDirty} />
        </CardContent>
      </Card>
      <Card>
        <CardHeader>
          <CardTitle>Mobile wallets</CardTitle>
          <CardDescription>The number shown to patients who pay from their own wallet.</CardDescription>
        </CardHeader>
        <CardContent className="grid gap-4 sm:grid-cols-2">
          <div className="space-y-3">
            <FinanceToggle form={form} name="jazzcashEnabled" label="JazzCash" />
            <FinanceField form={form} name="jazzcashNumber" label="JazzCash number" max={20} />
          </div>
          <div className="space-y-3">
            <FinanceToggle form={form} name="easypaisaEnabled" label="Easypaisa" />
            <FinanceField form={form} name="easypaisaNumber" label="Easypaisa number" max={20} />
          </div>
        </CardContent>
      </Card>
      <Card>
        <CardHeader><CardTitle>Payments</CardTitle></CardHeader>
        <CardContent>
          <FinanceToggle
            form={form}
            name="requireReference"
            label="Require a reference for every non-cash payment"
          />
        </CardContent>
      </Card>
      <StickySaveBar
        dirty={isDirty}
        saving={update.isPending}
        onSave={() => void onSubmit()}
        onReset={() => form.reset()}
      />
    </form>
  );
}
