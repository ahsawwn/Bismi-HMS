// Writes the pdfme half of a side-by-side comparison. Run the matching Rust
// command in the app to produce the other half, then compare before flipping
// the kind's engine in Settings → Templates.
import { mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import { generate } from "@pdfme/generator";
import { image, line, rectangle, text } from "@pdfme/schemas";

const source = join(process.cwd(), "src-tauri/src/pdf_builtins");
const output = join(process.cwd(), "artifacts/pdf-verification");
const plugins = { text, image, line, rectangle };

mkdirSync(output, { recursive: true });
let count = 0;
for (const file of readdirSync(source).filter((name) => name.endsWith(".json")).sort()) {
  const kind = file.replace(/\.json$/, "");
  const template = JSON.parse(readFileSync(join(source, file), "utf8"));
  const bytes = await generate({ template, inputs: template.sampledata, plugins });
  const target = join(output, `${kind}.pdf`);
  writeFileSync(target, bytes);
  console.log(`${kind.padEnd(22)} ${String(bytes.length).padStart(6)} B  ${target}`);
  count += 1;
}
console.log(`\nWrote ${count} comparison PDFs. Flip a kind only after its pair matches.`);
