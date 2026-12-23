import { Controller, type UseFormReturn } from "react-hook-form";

import {
  Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
} from "@/shared/components/ui/select";
import { cn } from "@/shared/lib/utils";
import {
  ROUTING_KINDS, type PrinterListResult, type PrinterTarget, type PrintingFormValues,
} from "../../schemas/settingsSchema";

const TARGET_LABEL: Record<PrinterTarget, string> = {
  thermal: "Thermal",
  desk: "A4",
  none: "Don't print",
};

interface Props {
  form: UseFormReturn<PrintingFormValues>;
  printers: PrinterListResult | undefined;
}

export function DocumentRoutingTable({ form, printers }: Props) {
  const routing = form.watch("routing");
  const thermalName = form.watch("thermalPrinterName");
  const deskName = form.watch("deskPrinterName");

  function printerFor(target: PrinterTarget): string | null {
    if (target === "thermal") return thermalName || null;
    if (target === "desk") return deskName || null;
    return null;
  }

  function foundFor(name: string | null): boolean {
    if (!name) return true;
    const list = printers?.printers ?? [];
    return list.length === 0 || list.some((printer) => printer.name === name);
  }

  const counts = { thermal: 0, desk: 0, none: 0 };
  for (const row of ROUTING_KINDS) {
    const target = routing[row.kind] ?? row.allowed[0];
    counts[target] += 1;
  }
  const thermalMissing = !thermalName && counts.thermal > 0;
  const deskMissing = !deskName && counts.desk > 0;

  return (
    <div className="space-y-3 rounded-lg border p-4">
      <div>
        <h3 className="text-sm font-medium">Which document goes to which printer</h3>
        <p className="text-xs text-muted-foreground">
          Changes here save with the rest of this form — click "Save printing settings" below.
        </p>
      </div>
      <div className="overflow-x-auto">
        <table className="w-full text-sm">
          <thead>
            <tr className="border-b text-left text-xs text-muted-foreground">
              <th className="py-2 pr-4 font-normal">Document</th>
              <th className="py-2 pr-4 font-normal">Printer</th>
              <th className="py-2 font-normal">Status</th>
            </tr>
          </thead>
          <tbody>
            {ROUTING_KINDS.map((row) => {
              const target = routing[row.kind] ?? row.allowed[0];
              const name = printerFor(target);
              const found = foundFor(name);
              const hint =
                target === "none"
                  ? "Printing disabled"
                  : name
                    ? found
                      ? `→ ${TARGET_LABEL[target]} printer (${name})`
                      : `→ ${TARGET_LABEL[target]} printer — NOT FOUND IN WINDOWS`
                    : `→ ${TARGET_LABEL[target]} printer — NOT SET`;
              const bad = target !== "none" && !name;
              return (
                <tr key={row.kind} className="border-b last:border-0">
                  <td className="py-2 pr-4">{row.label}</td>
                  <td className="py-2 pr-4">
                    <Controller
                      control={form.control}
                      name={`routing.${row.kind}`}
                      render={({ field }) => (
                        <Select
                          value={field.value ?? row.allowed[0]}
                          onValueChange={field.onChange}
                        >
                          <SelectTrigger className="h-8 w-40">
                            <SelectValue />
                          </SelectTrigger>
                          <SelectContent>
                            {row.allowed.map((option) => (
                              <SelectItem key={option} value={option}>
                                {TARGET_LABEL[option]}
                              </SelectItem>
                            ))}
                          </SelectContent>
                        </Select>
                      )}
                    />
                  </td>
                  <td className={cn("py-2 text-xs", bad || !found ? "text-destructive" : "text-muted-foreground")}>
                    {hint}
                  </td>
                </tr>
              );
            })}
          </tbody>
        </table>
      </div>

      <div className={cn("text-xs", thermalMissing || deskMissing ? "text-destructive" : "text-muted-foreground")}>
        {counts.thermal} document{counts.thermal === 1 ? "" : "s"} → thermal · {counts.desk} → A4 ·{" "}
        {counts.none} disabled · thermal printer: {thermalName || "MISSING"} · A4 printer: {deskName || "MISSING"}
        {(thermalMissing || deskMissing) && (
          <a href="#thermal-printer-section" className="ml-2 underline">
            [Fix]
          </a>
        )}
      </div>
    </div>
  );
}
