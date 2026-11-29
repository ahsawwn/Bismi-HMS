import { useEffect, useState } from "react";
import { zodResolver } from "@hookform/resolvers/zod";
import { Controller, useForm } from "react-hook-form";
import { Copy, Globe2 } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Checkbox } from "@/shared/components/ui/checkbox";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { serverFormSchema, type ServerFormValues } from "../schemas/settingsSchema";
import { useSettings, useUpdateSettings } from "../hooks/useSettings";
import { LanAddressCard } from "./LanAddressCard";
import { SettingsField } from "./SettingsField";
import { StickySaveBar } from "./StickySaveBar";

export function ServerSettingsTab() {
  const settings = useSettings();
  const update = useUpdateSettings();
  const [host, setHost] = useState("bismi.local");
  const form = useForm<ServerFormValues>({
    resolver: zodResolver(serverFormSchema),
    mode: "onBlur",
    defaultValues: { enabled: true, port: 3777, lanOverrideIp: "" },
  });

  useEffect(() => {
    if (typeof window !== "undefined") setHost(window.location.hostname || "bismi.local");
    if (!settings.data) return;
    form.reset({
      enabled: (settings.data["server.enabled"] ?? "true") === "true",
      port: Number(settings.data["server.port"] ?? "3777"),
      lanOverrideIp: settings.data["lan_override_ip"] ?? "",
    });
  }, [settings.data, form]);

  if (settings.isPending) return <Skeleton className="h-80 w-full rounded-lg" />;
  if (settings.isError) return <p className="text-sm text-destructive">{settings.error.message}</p>;

  const values = form.watch();
  const url = `https://${host}:${values.port}`;

  function onSubmit(next: ServerFormValues) {
    const entries = [
      { key: "server.enabled", value: String(next.enabled) },
      { key: "server.port", value: String(next.port) },
      { key: "lan_override_ip", value: next.lanOverrideIp },
    ].filter((entry) => (settings.data?.[entry.key] ?? "") !== entry.value);
    if (entries.length === 0) {
      toast.info("No changes to save");
      return;
    }
    // The LAN override applies on the next request; port/enable need a restart.
    const needsRestart = entries.some((entry) => entry.key.startsWith("server."));
    update.mutate(entries, {
      onSuccess: () => {
        form.reset(next);
        toast.success(
          needsRestart
            ? "Server settings saved. Restart the desktop app to apply them."
            : "LAN override saved and applied.",
        );
      },
      onError: (error) => toast.error(error.message),
    });
  }

  return (
    <form onSubmit={form.handleSubmit(onSubmit)} className="space-y-4">
      <Card>
        <CardHeader>
          <CardTitle>LAN server</CardTitle>
          <CardDescription>Share one database with trusted phones and reception PCs on the hospital network.</CardDescription>
        </CardHeader>
        <CardContent className="space-y-4">
          <Controller
            control={form.control}
            name="enabled"
            render={({ field }) => (
              <Label className="flex items-center gap-2 text-sm font-normal">
                <Checkbox checked={field.value} onCheckedChange={(checked) => field.onChange(checked === true)} />
                Enable the embedded server
              </Label>
            )}
          />
          <SettingsField id="server-port" label="Port" error={form.formState.errors.port?.message}>
            <Input id="server-port" type="number" {...form.register("port", { valueAsNumber: true })} />
          </SettingsField>
          <p className="text-xs text-muted-foreground">Default 3777. Never expose this port to the internet.</p>
        </CardContent>
      </Card>

      <LanAddressCard form={form} />

      <Card>
        <CardHeader>
          <CardTitle>Phone access</CardTitle>
          <CardDescription>Install the hospital CA certificate, then open this address on each phone.</CardDescription>
        </CardHeader>
        <CardContent className="flex flex-wrap items-center gap-4">
          <div className="flex size-24 items-center justify-center rounded-lg border bg-muted/30 text-muted-foreground">
            <Globe2 className="size-8" aria-hidden="true" />
          </div>
          <div className="space-y-2">
            <p className="text-sm font-medium">{url}</p>
            <p className="text-xs text-muted-foreground">Detected host: {host}</p>
            <Button
              type="button"
              variant="outline"
              size="sm"
              onClick={() => {
                void navigator.clipboard.writeText(url);
                toast.success("Phone link copied");
              }}
            >
              <Copy /> Copy link
            </Button>
            <p className="text-xs text-muted-foreground">
              QR rendering is pending an offline encoder; the link above is shareable today. See the LAN trust section in <code>docs/architecture.md</code>.
            </p>
          </div>
        </CardContent>
      </Card>

      <StickySaveBar
        dirty={form.formState.isDirty}
        saving={update.isPending}
        onSave={() => void form.handleSubmit(onSubmit)()}
        onReset={() => form.reset()}
      />
    </form>
  );
}
