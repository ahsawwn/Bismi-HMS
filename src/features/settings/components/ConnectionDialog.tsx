import { useEffect, useState } from "react";
import { Globe2, Server } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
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
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import {
  getServerUrl,
  normalizeServerUrl,
  setServerUrl,
} from "@/shared/lib/serverConfig";
import { isTauri } from "@/shared/lib/tauri";

/**
 * Shared database setup. The owner's PC runs the server; reception and lab
 * desktops point here so all desktops and phones read the same SQLite file.
 */
export function ConnectionDialog({
  open: controlledOpen,
  onOpenChange: controlledOnOpenChange,
}: {
  open?: boolean;
  onOpenChange?: (open: boolean) => void;
} = {}) {
  const [internalOpen, setInternalOpen] = useState(false);
  const open = controlledOpen ?? internalOpen;
  const [value, setValue] = useState("");
  const [current, setCurrent] = useState<string | null>(null);
  const [testing, setTesting] = useState(false);

  function setOpen(next: boolean) {
    if (controlledOnOpenChange) controlledOnOpenChange(next);
    else setInternalOpen(next);
  }

  useEffect(() => {
    if (!open) return;
    let active = true;
    void getServerUrl().then((url) => {
      if (active) {
        setCurrent(url);
        setValue(url ?? "");
      }
    });
    return () => {
      active = false;
    };
  }, [open]);

  async function test() {
    const url = normalizeServerUrl(value);
    if (!url) {
      toast.error("Enter a full address such as https://bismi.local:3777");
      return;
    }
    setTesting(true);
    try {
      const response = await fetch(`${url}/api/auth/status`);
      if (!response.ok) throw new Error(`HTTP ${response.status}`);
      toast.success("Server reachable");
    } catch (error) {
      toast.error(error instanceof Error ? error.message : "Server not reachable");
    } finally {
      setTesting(false);
    }
  }

  async function save() {
    const url = normalizeServerUrl(value);
    if (value.trim() && !url) {
      toast.error("Enter a full address such as https://bismi.local:3777");
      return;
    }
    await setServerUrl(url);
    toast.success(url ? "Connected to LAN server. Reloading…" : "Switched to local data. Reloading…");
    setOpen(false);
    window.location.reload();
  }

  return (
    <Dialog open={open} onOpenChange={setOpen}>
      {controlledOpen === undefined && (
        <DialogTrigger asChild>
          <Button variant="ghost" size="sm" className="w-full justify-start">
            <Globe2 className="size-4" />
            LAN connection
          </Button>
        </DialogTrigger>
      )}
      <DialogContent>
        <DialogHeader>
          <DialogTitle>LAN connection</DialogTitle>
          <DialogDescription>
            Point this device at the computer running the hospital server. All
            desktops and phones then share one database. Use the LAN name and
            install the hospital CA certificate first; leave blank for a
            standalone local database.
          </DialogDescription>
        </DialogHeader>
        <DialogBody>
          <div className="space-y-4">
            <div className="rounded-md border bg-muted/40 p-3 text-sm">
              <p className="flex items-center gap-2 font-medium">
                <Server className="size-4" />
                {current ? `LAN client → ${current}` : "Standalone local database"}
              </p>
              <p className="mt-1 text-xs text-muted-foreground">
                {isTauri()
                  ? "Desktop app. Switching mode reloads the window."
                  : "Browser client. Usually uses the address in the URL bar."}
              </p>
            </div>
            <div className="space-y-2">
              <Label htmlFor="server-url">Server address</Label>
              <Input
                id="server-url"
                value={value}
                onChange={(event) => setValue(event.target.value)}
                placeholder="https://bismi.local:3777"
                inputMode="url"
              />
              <p className="text-xs text-muted-foreground">
                https://bismi.local:3777 on the LAN once the CA is installed.
                Port 3777 is the default; plain http:// is a fallback only.
              </p>
            </div>
          </div>
        </DialogBody>
        <DialogFooter>
          <Button variant="outline" onClick={() => void test()} disabled={testing}>
            {testing ? "Testing…" : "Test connection"}
          </Button>
          <Button onClick={() => void save()}>Save &amp; reload</Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
