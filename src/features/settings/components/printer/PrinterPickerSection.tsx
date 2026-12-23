import { useState } from "react";
import { Controller, type UseFormReturn } from "react-hook-form";
import { ExternalLink, Loader2, Printer, RefreshCw } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Label } from "@/shared/components/ui/label";
import {
  Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
} from "@/shared/components/ui/select";
import { cn } from "@/shared/lib/utils";
import type {
  PrinterInfo, PrinterListResult, PrintingFormValues,
} from "../../schemas/settingsSchema";
import { useOpenWindowsPrinterSettings, useTestPrint } from "../../hooks/useSettings";

interface Props {
  form: UseFormReturn<PrintingFormValues>;
  field: "thermalPrinterName" | "deskPrinterName";
  target: "thermal" | "desk";
  title: string;
  description: string;
  printers: PrinterListResult | undefined;
  isPending: boolean;
  isError: boolean;
  onRefresh: () => void;
}

function statusRow(printer: PrinterInfo | undefined, configuredName: string, found: boolean) {
  if (!configuredName) {
    return { dot: "bg-muted-foreground/40", text: "Not saved yet — pick a printer below, then Save." };
  }
  if (!found) {
    return {
      dot: "bg-red-500",
      text: `Not found in Windows — "${configuredName}" may have been disconnected or its driver removed.`,
    };
  }
  if (!printer) {
    return { dot: "bg-muted-foreground/40", text: "Status unknown." };
  }
  switch (printer.status) {
    case "ready":
      return { dot: "bg-emerald-500", text: `Ready — ${printer.driverName || "driver OK"}` };
    case "offline":
      return { dot: "bg-amber-500", text: "Offline — check cable, power, paper" };
    case "paused":
      return { dot: "bg-amber-500", text: "Paused in Windows" };
    case "error":
      return { dot: "bg-red-500", text: "Error — check the printer in Windows" };
    default:
      return { dot: "bg-muted-foreground/40", text: "Status unknown" };
  }
}

export function PrinterPickerSection({
  form, field, target, title, description, printers, isPending, isError, onRefresh,
}: Props) {
  const [refreshing, setRefreshing] = useState(false);
  const openWindowsSettings = useOpenWindowsPrinterSettings();
  const testPrint = useTestPrint();
  const selected = form.watch(field);
  const savedName = target === "thermal" ? printers?.configuredThermal : printers?.configuredDesk;
  const found = target === "thermal" ? (printers?.thermalFound ?? true) : (printers?.deskFound ?? true);
  const list = printers?.printers ?? [];
  const selectedPrinter = list.find((printer) => printer.name === selected);
  const row = statusRow(selectedPrinter, selected, selected === savedName ? found : true);

  function refresh() {
    setRefreshing(true);
    onRefresh();
    setTimeout(() => setRefreshing(false), 400);
  }

  function runTestPrint() {
    testPrint.mutate(target, {
      onSuccess: (result) => toast.success(`Test print sent to ${result.printerName}`),
      onError: (error) => toast.error(error.message),
    });
  }

  function openSettings() {
    openWindowsSettings.mutate(undefined, {
      onError: (error) => toast.error(error.message),
    });
  }

  return (
    <div className="space-y-3 rounded-lg border p-4">
      <div className="flex items-center justify-between gap-2">
        <div>
          <h3 className="text-sm font-medium">{title}</h3>
          <p className="text-xs text-muted-foreground">{description}</p>
        </div>
        <Button type="button" variant="outline" size="sm" onClick={refresh} disabled={isPending || refreshing}>
          {refreshing || isPending ? <Loader2 className="animate-spin" /> : <RefreshCw />} Refresh list
        </Button>
      </div>

      {isError && (
        <p className="text-sm text-destructive">Could not list Windows printers.</p>
      )}
      {printers?.error && (
        <p className="text-sm text-destructive">{printers.error}</p>
      )}

      {list.length === 0 && !isPending ? (
        <div className="rounded-md border border-dashed p-4 text-center space-y-2">
          <p className="text-sm font-medium">No printers found in Windows.</p>
          <p className="text-xs text-muted-foreground">
            Install the {target === "thermal" ? "80mm thermal" : "A4"} printer driver in Windows first,
            then click Refresh.
          </p>
          <Button type="button" variant="outline" size="sm" onClick={openSettings}>
            <ExternalLink /> Open Windows Printer Settings
          </Button>
        </div>
      ) : (
        <>
          <div className="space-y-1.5">
            <Label htmlFor={`${field}-select`}>{title} printer</Label>
            <Controller
              control={form.control}
              name={field}
              render={({ field: controller }) => (
                <Select value={controller.value} onValueChange={controller.onChange}>
                  <SelectTrigger id={`${field}-select`}>
                    <SelectValue placeholder="Choose a printer…" />
                  </SelectTrigger>
                  <SelectContent>
                    {list.map((printer) => (
                      <SelectItem key={printer.name} value={printer.name}>
                        <Printer className="opacity-60" /> {printer.name}
                        {printer.isDefault ? " (Windows default)" : ""}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
              )}
            />
          </div>

          <div className="flex items-center gap-2 text-sm">
            <span className={cn("inline-block size-2 rounded-full", row.dot)} />
            <span>{row.text}</span>
            {row.dot === "bg-red-500" && (
              <Button type="button" variant="link" size="sm" className="h-auto p-0" onClick={openSettings}>
                Add printer in Windows
              </Button>
            )}
          </div>

          <p className="text-xs text-muted-foreground">
            Currently set to: {savedName ? savedName : "(nothing saved)"}
          </p>

          <Button
            type="button"
            variant="outline"
            size="sm"
            disabled={!selected || testPrint.isPending}
            onClick={runTestPrint}
          >
            {testPrint.isPending ? <Loader2 className="animate-spin" /> : <Printer />} Test print
          </Button>
        </>
      )}
    </div>
  );
}
