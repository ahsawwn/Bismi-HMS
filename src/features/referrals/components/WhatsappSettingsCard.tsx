import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { MessageCircle } from "lucide-react";
import { toast } from "sonner";
import { z } from "zod";

import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { FieldError, FormErrorBanner, FormField, FormLabel } from "@/shared/components/ui/form";
import { Input } from "@/shared/components/ui/input";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { openExternal } from "@/shared/lib/openExternal";
import { ToggleRow } from "@/features/earnings/components/CompensationSection";
import type { WhatsappSettings } from "../api/referralApi";
import { useSaveWhatsappSettings, useWhatsappSettings } from "../hooks/useReferrals";

const schema = z.object({
  enabled: z.boolean(),
  idcNumber: z.string().trim().regex(/^(92\d{10})?$/, "Use 92 then 10 digits, e.g. 923001234567"),
  idcName: z.string().trim().max(80),
});

const TEST_TEXT = "Test message from Bismi Complex Hospital — referral sharing is set up.";

/** Settings → Notifications: the external lab (IDC) WhatsApp target. URL scheme only, no API. */
export function WhatsappSettingsCard() {
  const settings = useWhatsappSettings();
  if (settings.isPending) return <Skeleton className="h-56 w-full" />;
  if (settings.isError) return <p className="text-sm text-destructive">{settings.error.message}</p>;
  return <WhatsappForm saved={settings.data} />;
}

function WhatsappForm({ saved }: { saved: WhatsappSettings }) {
  const save = useSaveWhatsappSettings();
  const form = useForm<WhatsappSettings>({ resolver: zodResolver(schema), defaultValues: saved });
  const onSubmit = form.handleSubmit((input) =>
    save.mutate(input, {
      onSuccess: (next) => {
        form.reset(next);
        toast.success("WhatsApp settings saved");
      },
      onError: (error) => toast.error(error.message),
    }),
  );
  const number = form.watch("idcNumber");
  const enabled = form.watch("enabled");

  return (
    <Card>
      <form onSubmit={onSubmit}>
        <CardHeader>
          <CardTitle className="flex items-center gap-2"><MessageCircle className="size-5" /> WhatsApp — external lab referrals</CardTitle>
          <CardDescription>
            Referral tests (Vit D, B12, HbA1c…) are shared with the IDC representative through a WhatsApp link.
            Nothing is sent automatically: staff tap Send in WhatsApp.
          </CardDescription>
        </CardHeader>
        <CardContent className="space-y-4">
          <FormErrorBanner mutation={save} />
          <ToggleRow id="wa-enabled" checked={enabled} label="Enabled"
            onChange={(value) => form.setValue("enabled", value, { shouldDirty: true })}
            hint="Off disables every “Share with IDC” button." />
          <div className="grid gap-4 sm:grid-cols-2">
            <FormField>
              <FormLabel htmlFor="wa-number">IDC number</FormLabel>
              <Input id="wa-number" inputMode="numeric" placeholder="923001234567" className="tabular" {...form.register("idcNumber")} />
              <FieldError message={form.formState.errors.idcNumber?.message} />
            </FormField>
            <FormField>
              <FormLabel htmlFor="wa-name">IDC name</FormLabel>
              <Input id="wa-name" placeholder="IDC Representative" {...form.register("idcName")} />
              <FieldError message={form.formState.errors.idcName?.message} />
            </FormField>
          </div>
        </CardContent>
        <CardFooter className="justify-end gap-2">
          <Button type="button" variant="outline" disabled={!/^92\d{10}$/.test(number)}
            onClick={() => void openExternal(`https://wa.me/${number}?text=${encodeURIComponent(TEST_TEXT)}`)
              .catch((error: Error) => toast.error(error.message))}>
            Send test message
          </Button>
          <Button type="submit" loading={save.isPending} disabled={!form.formState.isDirty}>Save</Button>
        </CardFooter>
      </form>
    </Card>
  );
}
