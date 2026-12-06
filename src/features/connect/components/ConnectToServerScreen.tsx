import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { CircleCheck, CircleX, Wifi } from "lucide-react";
import { toast } from "sonner";

import { AuthShell } from "@/features/auth/components/AuthShell";
import { Alert, AlertDescription, AlertTitle } from "@/shared/components/ui/alert";
import { Button } from "@/shared/components/ui/button";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { useLocalIp, useSaveServer, useServerUrl, useTestServer } from "../hooks/useServerConnection";
import { connectFormSchema, subnetPrefix, type ConnectFormInput } from "../schemas/connectSchema";
import { FormMessage } from "@/shared/components/ui/form";

interface ConnectToServerScreenProps {
  /** Called after the address is tested and saved. */
  onConnected?: (url: string) => void;
}

/**
 * First screen of the Android app (and the "Change server" target): staff
 * enter the desktop's LAN address, test it, and save it before login.
 */
export function ConnectToServerScreen({ onConnected }: ConnectToServerScreenProps) {
  const current = useServerUrl();
  const localIp = useLocalIp().data ?? null;
  const test = useTestServer();
  const save = useSaveServer();
  const form = useForm<ConnectFormInput>({
    resolver: zodResolver(connectFormSchema),
    values: { address: current.data?.replace(/^http:\/\//, "") ?? "" },
    resetOptions: { keepDirtyValues: true },
  });
  const { register, formState } = form;

  const onTest = form.handleSubmit((values) => {
    save.reset();
    test.mutate(values.address);
  });

  const onSave = form.handleSubmit((values) =>
    save.mutate(values.address, {
      onSuccess: (url) => {
        toast.success(`Connected to ${url}`);
        onConnected?.(url);
      },
    }),
  );

  const failure = save.error ?? test.error;

  return (
    <AuthShell
      title="Connect to the hospital server"
      description="Enter the address of the reception computer that runs the hospital system. This device must be on the hospital Wi-Fi."
    >
      <form onSubmit={onSave} className="space-y-4">
        <div className="flex flex-col gap-1.5">
          <Label htmlFor="server-address">Server address</Label>
          <Input
            id="server-address"
            inputMode="url"
            autoCapitalize="none"
            autoCorrect="off"
            spellCheck={false}
            placeholder={localIp ? `${subnetPrefix(localIp)}10:3777` : "192.168.1.10:3777"}
            className="h-11"
            {...register("address", { onChange: () => test.reset() })}
          />
          {formState.errors.address && (
            <FormMessage>
              {formState.errors.address.message}
            </FormMessage>
          )}
          <p className="text-xs text-muted-foreground">
            Shown in Settings on the server computer. Port 3777 is added if you leave it out.
          </p>
          {localIp && (
            <p className="text-xs text-muted-foreground">
              This device is <span className="tabular font-medium text-foreground">{localIp}</span>; the
              server usually starts with <span className="tabular">{subnetPrefix(localIp)}</span>
            </p>
          )}
        </div>

        {test.isSuccess && !failure && (
          <Alert>
            <CircleCheck aria-hidden="true" />
            <AlertTitle>Server reachable</AlertTitle>
            <AlertDescription>{test.data}</AlertDescription>
          </Alert>
        )}
        {failure && (
          <Alert variant="destructive">
            <CircleX aria-hidden="true" />
            <AlertTitle>Could not connect</AlertTitle>
            <AlertDescription>{failure.message}</AlertDescription>
          </Alert>
        )}

        <div className="grid gap-2 sm:grid-cols-2">
          <Button
            type="button"
            variant="outline"
            className="h-11"
            onClick={() => void onTest()}
            loading={test.isPending}
          >
            <Wifi aria-hidden="true" /> Test connection
          </Button>
          <Button type="submit" className="h-11" loading={save.isPending}>
            {save.isPending ? "Connecting…" : "Save & continue"}
          </Button>
        </div>
      </form>
    </AuthShell>
  );
}
