import type { IvSlip, IvSlipItem } from "../schemas/ivSlipSchema";

/** Same wording as the Rust slip (`iv_slip_print.rs`); change both together. */
export function ivItemLines(item: IvSlipItem): string[] {
  const lines = [`Fluid: ${[item.fluid, item.volume].filter(Boolean).join(" ")}`];
  const rate = [item.rate && `Rate: ${item.rate}`, item.duration && `Duration: ${item.duration}`]
    .filter(Boolean)
    .join(" · ");
  if (rate) lines.push(rate);
  for (const additive of item.additives) lines.push(`    + ${additive}`);
  if (item.notes) lines.push(`    ${item.notes}`);
  return lines;
}

/** Field values for the `iv_order_80mm` pdfme template. */
export function ivSlipInput(slip: IvSlip): Record<string, string> {
  const meta = [slip.tokenLabel && `Token ${slip.tokenLabel}`, slip.date, slip.time].filter(Boolean);
  return {
    hospitalName: slip.hospitalName,
    meta: meta.join(" · "),
    patient: slip.cnic ? `${slip.patientName} · ${slip.cnic}` : slip.patientName,
    doctor: `Doctor: ${slip.doctorName}`,
    ivItems: slip.items.map((item) => ivItemLines(item).join("\n")).join("\n\n"),
    verification: `Verification code: ${slip.verificationCode}`,
  };
}
