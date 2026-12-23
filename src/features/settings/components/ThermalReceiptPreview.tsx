import { useState } from "react";
import type { PrintingFormValues, SettingsMap } from "../schemas/settingsSchema";
import { Button } from "@/shared/components/ui/button";

type PreviewKind = "token" | "invoice";

interface Props {
  values: PrintingFormValues;
  settings: SettingsMap;
}

function Row({ label, value }: { label: string; value: string }) {
  return (
    <div className="flex justify-between gap-2">
      <span className="truncate">{label}</span>
      <span className="shrink-0 tabular">{value}</span>
    </div>
  );
}

export function ThermalReceiptPreview({ values, settings }: Props) {
  const [kind, setKind] = useState<PreviewKind>("token");
  const width = values.thermalPaperWidth === "58mm" ? 232 : 320;
  const lineHeight = 1 + values.thermalLineGapDots / 24;
  const hospital = settings["hospital.name"] || "BISMI COMPLEX HOSPITAL";
  const address = settings["hospital.address"] || "Rawalpindi";
  const phone = settings["hospital.phone"] || "051-0000000";
  const nameClass =
    values.thermalHospitalFont === "regular"
      ? "font-normal"
      : values.thermalHospitalFont === "double-height"
        ? "text-[13px] font-bold tracking-wide"
        : "font-bold";

  return (
    <div className="space-y-2">
      <div className="flex items-center justify-between gap-2">
        <span className="text-xs font-medium">Live thermal preview</span>
        <div className="flex gap-1">
          {(["token", "invoice"] as const).map((option) => (
            <Button
              key={option}
              type="button"
              size="sm"
              variant={kind === option ? "secondary" : "ghost"}
              className="h-7 px-2 text-xs capitalize"
              onClick={() => setKind(option)}
            >
              {option}
            </Button>
          ))}
        </div>
      </div>
      <div className="flex justify-center overflow-auto rounded-md border bg-muted/30 p-4">
        <div
          className="shrink-0 rounded-sm border bg-card p-3 font-mono text-[10px] text-card-foreground"
          style={{ width, lineHeight }}
        >
          {values.thermalLogoEnabled && (
            <div className="mx-auto mb-2 flex h-10 w-10 items-center justify-center rounded-full border-2 border-current text-[9px] font-bold">
              BCH
            </div>
          )}
          <div className={`text-center ${nameClass}`}>{hospital}</div>
          <div className="text-center">{address}</div>
          <div className="text-center">{phone}</div>
          <div className="my-2 border-t border-dashed" />
          {kind === "token" ? (
            <>
              <div className="text-center font-bold">YOUR TOKEN</div>
              <div className="mb-2 text-center text-base font-bold">T-001</div>
              <Row label="Date" value="29-Nov-2026" />
              <Row label="Time" value="15:30" />
              <div className="my-2 border-t border-dashed" />
              <Row label="Name" value="John Doe" />
              <Row label="Doctor" value="Dr Ahmed Khan" />
              <Row label="Shift" value="morning" />
              <div className="my-2 border-t border-dashed" />
              <Row label="Consultation fee" value="Rs 500.00" />
            </>
          ) : (
            <>
              <div className="text-center font-bold">INVOICE</div>
              <div className="mb-2 text-center font-bold">BCH-20261129-0001</div>
              <Row label="Date" value="29-Nov-2026" />
              <div className="my-2 border-t border-dashed" />
              <Row label="Patient" value="John Doe" />
              <Row label="Doctor" value="Dr Ahmed Khan" />
              <div className="my-2 border-t border-dashed" />
              <Row label="Consultation x1" value="Rs 500.00" />
              <Row label="Subtotal" value="Rs 500.00" />
              <Row label="Paid (cash)" value="Rs 500.00" />
              <div className="my-2 border-t-2 border-dashed" />
              <div className="text-center font-bold">PAID IN FULL</div>
            </>
          )}
          <div className="mt-3 whitespace-pre-line text-center">
            {values.thermalFooterMessage.replace(/\\n/g, "\n")}
          </div>
        </div>
      </div>
      <p className="text-center text-xs text-muted-foreground">
        Preview follows unsaved edits. Save to apply them to the next token or invoice.
      </p>
    </div>
  );
}
