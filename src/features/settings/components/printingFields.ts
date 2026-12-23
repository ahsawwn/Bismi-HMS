import {
  ROUTING_KINDS,
  type PrintingFormValues,
  type PrintRouting,
  type SettingsMap,
  type ThermalHospitalFont,
  type ThermalPaperWidth,
} from "../schemas/settingsSchema";

function defaultRouting(): PrintRouting {
  const routing: PrintRouting = {};
  for (const row of ROUTING_KINDS) {
    routing[row.kind] = row.allowed.includes("desk") && !row.allowed.includes("thermal")
      ? "desk"
      : "thermal";
  }
  return routing;
}

export const PRINTING_DEFAULTS: PrintingFormValues = {
  autoTokenSlip: false,
  autoInvoiceReceipt: false,
  thermalPrinterName: "",
  deskPrinterName: "",
  routing: defaultRouting(),
  thermalLogoEnabled: true,
  thermalHospitalFont: "bold",
  thermalPaperWidth: "80mm",
  thermalLineGapDots: 4,
  thermalFooterMessage: "Thank you for visiting!",
  displayShowFullName: false,
  displayMessage: "",
  invoiceFormat: "80mm",
};

function parseRouting(raw: string | undefined): PrintRouting {
  const routing = defaultRouting();
  if (!raw) return routing;
  try {
    const stored = JSON.parse(raw) as Record<string, unknown>;
    for (const row of ROUTING_KINDS) {
      const value = stored[row.kind];
      if (typeof value === "string" && (row.allowed as string[]).includes(value)) {
        routing[row.kind] = value as PrintRouting[string];
      }
    }
  } catch {
    // Unparsable JSON falls back to the defaults above.
  }
  return routing;
}

export function printingFromSettings(settings: SettingsMap): PrintingFormValues {
  const text = (key: string, fallback = "") => settings[key] ?? fallback;
  const flag = (key: string, fallback = false) => {
    const value = settings[key];
    return value === undefined ? fallback : value.toLowerCase() === "true";
  };
  const dots = Number(text("print.thermal_line_gap_dots", "4"));
  const font = text("print.thermal_hospital_font", "bold");
  const width = text("print.thermal_paper_width", "80mm");
  return {
    autoTokenSlip: flag("print.auto_token_slip"),
    autoInvoiceReceipt: flag("print.auto_invoice_receipt"),
    thermalPrinterName: text("print.thermal_printer_name"),
    deskPrinterName: text("print.desk_printer_name"),
    routing: parseRouting(settings["print.routing"]),
    thermalLogoEnabled: flag("print.thermal_logo_enabled", true),
    thermalHospitalFont: (["regular", "bold", "double-height"].includes(font)
      ? font
      : "bold") as ThermalHospitalFont,
    thermalPaperWidth: (width === "58mm" ? "58mm" : "80mm") as ThermalPaperWidth,
    thermalLineGapDots: Number.isInteger(dots) ? Math.min(8, Math.max(0, dots)) : 4,
    thermalFooterMessage: text("print.thermal_footer_message", "Thank you for visiting!"),
    displayShowFullName: flag("queue.display_show_full_name"),
    displayMessage: text("queue.display_message"),
    invoiceFormat: text("print.invoice_format") === "half-a4" ? "half-a4" : "80mm",
  };
}

export function printingChanges(
  settings: SettingsMap,
  values: PrintingFormValues,
): Array<{ key: string; value: string }> {
  const pairs: Array<[string, string]> = [
    ["print.auto_token_slip", String(values.autoTokenSlip)],
    ["print.auto_invoice_receipt", String(values.autoInvoiceReceipt)],
    ["print.thermal_printer_name", values.thermalPrinterName],
    ["print.desk_printer_name", values.deskPrinterName],
    ["print.routing", JSON.stringify(values.routing)],
    ["print.thermal_logo_enabled", String(values.thermalLogoEnabled)],
    ["print.thermal_hospital_font", values.thermalHospitalFont],
    ["print.thermal_paper_width", values.thermalPaperWidth],
    ["print.thermal_line_gap_dots", String(values.thermalLineGapDots)],
    ["print.thermal_footer_message", values.thermalFooterMessage],
    ["print.invoice_format", values.invoiceFormat],
    ["queue.display_show_full_name", String(values.displayShowFullName)],
    ["queue.display_message", values.displayMessage],
  ];
  return pairs
    .filter(([key, value]) => (settings[key] ?? "") !== value)
    .map(([key, value]) => ({ key, value }));
}
