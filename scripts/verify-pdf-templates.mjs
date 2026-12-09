// Writes the pdfme half of a side-by-side comparison. Run the matching Rust
// command in the app to produce the other half, then compare before flipping
// the kind's engine in Settings → Templates.
// `--credit "ahsawwn · ahsawwn.com"` adds the developer credit the way
// renderPdf does (src/shared/lib/pdfCredit.ts), to check its placement.
import { mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import { getDefaultFont } from "@pdfme/common";
import { generate } from "@pdfme/generator";
import { image, line, rectangle, svg, text } from "@pdfme/schemas";
import { createServer } from "vite";

const source = join(process.cwd(), "src-tauri/src/pdf_builtins");
const creditFlag = process.argv.indexOf("--credit");
const credit = creditFlag > 0 ? process.argv[creditFlag + 1] : null;
const output = join(process.cwd(), credit ? "artifacts/pdf-verification-credit" : "artifacts/pdf-verification");
const plugins = { text, image, line, rectangle, svg };

const face = (file) => ({
  data: new Uint8Array(readFileSync(join(process.cwd(), `src/assets/fonts/source-sans-3/SourceSans3-${file}.ttf`))),
});
const font = {
  ...getDefaultFont(),
  SourceSans: face("Regular"),
  SourceSansSemibold: face("Semibold"),
  SourceSansBold: face("Bold"),
  SourceSansItalic: face("It"),
};

// Vite compiles the app's own lab report layout, so this is what staff will get.
const vite = await createServer({ server: { middlewareMode: true, hmr: false }, appType: "custom", logLevel: "error" });
const { expandLabReport } = await vite.ssrLoadModule("/src/shared/lib/labReport/expand.ts");
const { expandStatement } = await vite.ssrLoadModule("/src/shared/lib/statement/expand.ts");
const { expandPrescription } = await vite.ssrLoadModule("/src/shared/lib/prescription/expand.ts");
const { withDeveloperCredit } = await vite.ssrLoadModule("/src/shared/lib/pdfCredit.ts");
const { prescriptionSample } = await import("./prescription-builtin.mjs");

/** A prescription with enough medicines to run onto a second page. */
function longPrescriptionSample(sample) {
  const items = Array.from({ length: 24 }, (_, i) => ({ ...sample.items[i % sample.items.length] }));
  return { ...sample, items };
}

/** A statement long enough to run onto further pages, with a reversal. */
function longStatementSample(sample) {
  const visits = Array.from({ length: 14 }, (_, v) => {
    const charges = Array.from({ length: 3 }, (_, c) => ({
      description: c === 0 ? "Consultation" : `Lab test ${v + 1}.${c}`,
      amountPaise: 50000, paidPaise: c === 0 ? 50000 : 0, balancePaise: c === 0 ? 0 : 50000,
    }));
    return {
      visitId: 3000 + v, label: `INV-202611${String(v + 1).padStart(2, "0")}-001`,
      businessDate: `2026-11-${String(v + 1).padStart(2, "0")}`, doctorName: "Dr. Ahmed Khan", charges,
      amountPaise: 150000, paidPaise: 50000, balancePaise: 100000,
    };
  });
  const payments = visits.map((visit) => ({
    businessDate: visit.businessDate, method: "Cash", chargeDescription: "Consultation",
    reference: null, amountPaise: 50000, reversal: false,
  }));
  payments.push({ ...payments[0], amountPaise: -50000, reversal: true, method: "Cash" });
  payments.push({ ...payments[0], method: "Card", reference: "APPR-9" });
  return {
    ...sample, visits, payments, totalBilledPaise: 2100000, totalPaidPaise: 700000, outstandingPaise: 1400000,
  };
}

/** A second lab sample that has to run onto further pages. */
function longLabSample(sample) {
  const rows = (category, profile, count, name) => Array.from({ length: count }, (_, i) => ({
    name: `${name} ${i + 1}`, category, profile, result: String(10 + i), unit: "mg/dL",
    reference: "8 - 20", refMin: 8, refMax: 20,
  }));
  const tests = [
    ...JSON.parse(sample.tests),
    ...rows("Biochemistry", "RFT Profile", 6, "RFT analyte"),
    ...rows("Biochemistry", "LIPID Profile", 6, "Lipid fraction"),
    ...rows("Hormones", "TFT Profile", 3, "Thyroid hormone"),
    ...rows("Serology", null, 8, "Serology test"),
    {
      name: "Culture and sensitivity", category: "Microbiology",
      result: "Heavy growth of Escherichia coli. Sensitive to amikacin, nitrofurantoin and meropenem.\nResistant to ampicillin and ciprofloxacin.",
    },
    ...rows("Urine", "Urine Routine Profile", 60, "Urine parameter"),
  ];
  return { ...sample, tests, pathologist_name: "Sana Malik", pathologist_pmdc: "12345-P" };
}

mkdirSync(output, { recursive: true });
let count = 0;
async function write(name, template, input) {
  const ready = withDeveloperCredit(template, credit);
  const bytes = await generate({ template: ready, inputs: [input], plugins, options: { font } });
  const target = join(output, `${name}.pdf`);
  writeFileSync(target, bytes);
  console.log(`${name.padEnd(22)} ${String(bytes.length).padStart(6)} B  ${target}`);
  count += 1;
}

try {
  for (const file of readdirSync(source).filter((name) => name.endsWith(".json")).sort()) {
    const kind = file.replace(/\.json$/, "");
    const template = JSON.parse(readFileSync(join(source, file), "utf8"));
    const [sample] = template.sampledata;
    if (kind === "patient_statement_a4") {
      for (const [name, data] of [[kind, sample], [`${kind}-long`, longStatementSample(sample)]]) {
        const ready = await expandStatement(template, data, font);
        await write(name, ready.template, ready.input);
      }
      continue;
    }
    if (kind === "prescription_a4") {
      for (const [name, data] of [[kind, prescriptionSample], [`${kind}-long`, longPrescriptionSample(prescriptionSample)]]) {
        const ready = await expandPrescription(template, data, font);
        await write(name, ready.template, ready.input);
      }
      continue;
    }
    if (kind !== "lab_report_a4") {
      await write(kind, template, sample);
      continue;
    }
    for (const [name, data] of [[kind, sample], [`${kind}-long`, longLabSample(sample)]]) {
      const ready = await expandLabReport(template, data, font);
      await write(name, ready.template, ready.input);
    }
  }
} finally {
  await vite.close();
}
console.log(`\nWrote ${count} comparison PDFs. Flip a kind only after its pair matches.`);
