import { CheckCircle2, Smartphone, XCircle } from "lucide-react";
import type { UseFormReturn } from "react-hook-form";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Input } from "@/shared/components/ui/input";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { useLanInfo, useLanProbe } from "../hooks/useSettings";
import type { ServerFormValues } from "../schemas/settingsSchema";
import { SettingsField } from "./SettingsField";

/**
 * LAN diagnostics: the auto-detected address, a manual override (saved with
 * the rest of the tab, applied on the next request) and a reachability test
 * against the public `/api/auth/status` probe at the address phones use.
 */
export function LanAddressCard({ form }: { form: UseFormReturn<ServerFormValues> }) {
  const info = useLanInfo();
  const probe = useLanProbe();
  const port = form.watch("port");
  const effective = info.data?.effectiveIp ?? null;

  function test() {
    if (!effective) {
      toast.error("No LAN address yet. Connect to the hospital network or set an override.");
      return;
    }
    probe.mutate(
      { host: effective, port },
      { onError: (error) => toast.error(error.message) },
    );
  }

  return (
    <Card>
      <CardHeader>
        <CardTitle>LAN address</CardTitle>
        <CardDescription>
          Devices in the same /24 as this address may use the system. Override it when the
          wrong network adapter (VPN, second Wi-Fi) is detected.
        </CardDescription>
      </CardHeader>
      <CardContent className="space-y-4">
        <div className="space-y-1.5">
          <p className="text-sm font-medium">Detected IP</p>
          {info.isPending ? (
            <Skeleton className="h-5 w-40" />
          ) : info.isError ? (
            <p className="text-sm text-destructive">{info.error.message}</p>
          ) : (
            <p className="tabular text-sm">
              {info.data.detectedIps.length > 0 ? info.data.detectedIps.join(", ") : "None found"}
            </p>
          )}
        </div>
        <SettingsField
          id="lan-override"
          label="Manual override"
          hint="Leave blank to auto-detect. Private IPv4 only, e.g. 192.168.1.10."
          error={form.formState.errors.lanOverrideIp?.message}
        >
          <Input
            id="lan-override"
            inputMode="decimal"
            placeholder="Auto-detect"
            className="tabular max-w-xs"
            {...form.register("lanOverrideIp")}
          />
        </SettingsField>
        <div className="space-y-2">
          <p className="text-sm text-muted-foreground">
            In use:{" "}
            <span className="tabular font-medium text-foreground">
              {effective ?? "none — only this PC can connect"}
            </span>
          </p>
          <Button type="button" variant="outline" size="sm" onClick={test} disabled={probe.isPending}>
            <Smartphone /> {probe.isPending ? "Testing…" : "Test from phone"}
          </Button>
          {probe.data && (
            <div className="flex items-start gap-2 rounded-md border bg-muted/30 p-3 text-sm">
              {probe.data.ok ? (
                <CheckCircle2 className="mt-0.5 size-4 shrink-0 text-primary" aria-hidden="true" />
              ) : (
                <XCircle className="mt-0.5 size-4 shrink-0 text-destructive" aria-hidden="true" />
              )}
              <div className="min-w-0">
                <p className="break-all font-medium">{probe.data.url}/api/auth/status</p>
                <p className="break-all text-muted-foreground">{probe.data.detail}</p>
              </div>
            </div>
          )}
          <p className="text-xs text-muted-foreground">
            Tests the address phones use. Save an override first; it applies immediately.
          </p>
        </div>
      </CardContent>
    </Card>
  );
}
