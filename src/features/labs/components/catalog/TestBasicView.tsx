import type { ReactNode } from "react";

import { formatMoney } from "@/shared/lib/utils";
import { RESULT_TYPE_LABELS, canonicalCategory } from "../../lib/lab-catalog";
import type { LabTest } from "../../schemas/labSchema";

function Row({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="grid grid-cols-[9rem_1fr] gap-3 border-b py-2.5 text-sm last:border-b-0">
      <dt className="text-muted-foreground">{label}</dt>
      <dd className="min-w-0 break-words">{children}</dd>
    </div>
  );
}

export function TestBasicView({ test, showPrice }: { test: LabTest; showPrice: boolean }) {
  return (
    <dl>
      <Row label="Name">{test.name}</Row>
      <Row label="Code">{test.code ? <span className="font-mono">{test.code}</span> : "—"}</Row>
      <Row label="Category">{canonicalCategory(test.category) ?? test.category ?? "—"}</Row>
      <Row label="Sample type">{test.sampleType ?? "—"}</Row>
      <Row label="Unit">{test.unit ?? "—"}</Row>
      {showPrice && (
        <Row label="Price">
          <span className="tabular">{formatMoney(test.pricePaise ?? 0)}</span>
        </Row>
      )}
      <Row label="Result type">{test.formula ? "Calculated (numeric)" : RESULT_TYPE_LABELS[test.resultType]}</Row>
      <Row label="Visibility">
        {test.visibility === "lab_only" ? "Lab only — referral test (IDC); hidden from reception and doctors" : "All"}
      </Row>
      <Row label="Free-text range">{test.referenceRange ?? "—"}</Row>
      <Row label="Status">{test.active ? "Available for new orders" : "Inactive — hidden from new orders"}</Row>
      <Row label="Usage">
        <span className="tabular">
          Ordered {test.orderCount} {test.orderCount === 1 ? "time" : "times"} · {test.resultCount} results
        </span>
      </Row>
    </dl>
  );
}
