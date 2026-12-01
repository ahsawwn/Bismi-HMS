// Writes the pdfme half of a side-by-side comparison. Run the matching Rust
// command in the app to produce the other half, then compare before flipping
// the kind's engine in Settings → Templates.
import { mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import { getDefaultFont } from "@pdfme/common";
import { generate } from "@pdfme/generator";
import { image, line, rectangle, svg, text } from "@pdfme/schemas";
import { createServer } from "vite";

const source = join(process.cwd(), "src-tauri/src/pdf_builtins");
const output = join(process.cwd(), "artifacts/pdf-verification");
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
  const bytes = await generate({ template, inputs: [input], plugins, options: { font } });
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
