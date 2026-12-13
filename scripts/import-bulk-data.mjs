#!/usr/bin/env node
// Bulk-imports Pakistani names and essential/branded drugs from verified open
// datasets into migrations 059 (names) and 060 (drugs). Re-run any time; it
// re-fetches, re-dedupes against the existing seed migrations, and overwrites
// the two generated .sql files with a fresh snapshot. Writes scripts/out/*.

import { writeFileSync, mkdirSync, readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";

const __dirname = dirname(fileURLToPath(import.meta.url));
const ROOT = join(__dirname, "..");
const OUT_DIR = join(__dirname, "out");
mkdirSync(OUT_DIR, { recursive: true });

const NAMES_DATASET = "muhammadUsman31254/urdu-english-name-variants";
const DRUG_REGISTRY = "opendoc-pakistan/pakistan_drug_registry";

const rejected = [];
function reject(kind, value, reason) {
  rejected.push({ kind, value, reason });
}

function looksLikeJunk(text) {
  if (typeof text !== "string") return true;
  const t = text.trim();
  // <3, not <2: a handful of upstream rows are truncated 2-letter fragments
  // ("An", "As") that are not real standalone names or drug names.
  if (t.length < 3) return true;
  if (/[0-9]/.test(t)) return true;
  if (/<[a-z/][\s\S]*>/i.test(t)) return true; // html/script tags
  // Reject anything outside printable ASCII + space (catches mojibake/
  // replacement characters, e.g. a stray U+25A1 "□" seen in the upstream
  // essential_medicines.jsonl prefixed onto an otherwise-clean row).
  if (/[^\x20-\x7E]/.test(t)) return true;
  return false;
}

async function fetchJson(url) {
  const res = await fetch(url);
  if (!res.ok) {
    throw new Error(`HTTP ${res.status} fetching ${url}`);
  }
  return res.json();
}

async function fetchText(url) {
  const res = await fetch(url);
  if (!res.ok) {
    throw new Error(`HTTP ${res.status} fetching ${url}`);
  }
  return res.text();
}

// ---------------------------------------------------------------------------
// PART 1: names, via the HF datasets-server rows API (avoids needing a
// parquet parser; the dataset itself ships only as parquet).
// ---------------------------------------------------------------------------

async function fetchAllNameRows() {
  const pageSize = 100;
  const first = await fetchJson(
    `https://datasets-server.huggingface.co/rows?dataset=${encodeURIComponent(
      NAMES_DATASET
    )}&config=default&split=train&offset=0&length=${pageSize}`
  );
  const total = first.num_rows_total;
  const rows = [...first.rows];
  for (let offset = pageSize; offset < total; offset += pageSize) {
    const page = await fetchJson(
      `https://datasets-server.huggingface.co/rows?dataset=${encodeURIComponent(
        NAMES_DATASET
      )}&config=default&split=train&offset=${offset}&length=${pageSize}`
    );
    rows.push(...page.rows);
  }
  if (rows.length !== total) {
    throw new Error(`Expected ${total} name rows, got ${rows.length}`);
  }
  return rows.map((r) => r.row);
}

function parseExistingNames(sql) {
  // Extracts ('Name','gender','type') tuples from the 057 seed migration so
  // the bulk import never re-inserts a name the seed already has under the
  // same (name, name_type) pair.
  const seen = new Set();
  const tupleRe = /\('([^']*)','(male|female|other)','(first|middle|last|prefix)'\)/g;
  let m;
  while ((m = tupleRe.exec(sql))) {
    seen.add(`${m[1].toLowerCase()}|${m[3]}`);
  }
  return seen;
}

async function buildNamesImport() {
  const seedSql = readFileSync(
    join(ROOT, "src-tauri/src/db/migrations/057_pakistani_names.sql"),
    "utf8"
  );
  const existing = parseExistingNames(seedSql);
  const rows = await fetchAllNameRows();

  const toInsert = [];
  const seenThisRun = new Set();

  function consider(name, source) {
    const trimmed = (name ?? "").trim();
    if (looksLikeJunk(trimmed)) {
      reject("name", trimmed, "too short, has digits, or has markup");
      return;
    }
    const key = `${trimmed.toLowerCase()}|first`;
    if (existing.has(key)) {
      reject("name", trimmed, "duplicate of seed (057) name+type");
      return;
    }
    if (seenThisRun.has(key)) {
      reject("name", trimmed, "duplicate within this import");
      return;
    }
    seenThisRun.add(key);
    toInsert.push({ name: trimmed, source });
  }

  for (const row of rows) {
    consider(row.en_std, "hf-urdu-en");
    const variants = (row.en_var ?? "").split(",").map((v) => v.trim()).filter(Boolean);
    for (const v of variants) {
      consider(v, "hf-urdu-en-variant");
    }
  }

  return { toInsert, fetchedRowCount: rows.length };
}

function genderBucket(index, total) {
  // No gender signal exists in this dataset (confirmed from its schema).
  // Rather than guess and risk misgendering, every imported name is
  // gender = NULL ("unknown"), same as the task's fallback rule.
  return null;
}

function buildNamesMigrationSql(toInsert) {
  const lines = [
    "-- Migration 059: bulk-imported Pakistani names (provenance + real data)",
    "-- Source: HuggingFace dataset 'muhammadUsman31254/urdu-english-name-variants'",
    "-- (https://huggingface.co/datasets/muhammadUsman31254/urdu-english-name-variants).",
    "-- The npm package 'pakdatakit' was evaluated as a secondary source per the",
    "-- original import brief but does not contain any name data (it is a",
    "-- CNIC/phone/IBAN/Raast-QR validation utility) -- it is not used here.",
    "-- No gender signal exists in the source dataset, so every imported row has",
    "-- gender = NULL rather than a guessed value.",
    "-- frequency = 0 (below the seed rows' default of 1): autocomplete must",
    "-- keep ranking the curated 057 seed names first; bulk long-tail names only",
    "-- fill remaining result slots, never bump a seeded name out of the top N.",
    "",
    "ALTER TABLE pakistani_names ADD COLUMN source TEXT NOT NULL DEFAULT 'seed';",
    "CREATE INDEX idx_pk_names_source ON pakistani_names(source);",
    "",
    // SQLite has no "AS v(col1, col2)" column-alias-list syntax on a VALUES
    // subquery (that's Postgres/MySQL8) -- it only exposes the default
    // column1/column2 names, referenced through the table alias.
    "INSERT INTO pakistani_names (name, gender, name_type, source, frequency)",
    "SELECT v.column1, NULL, 'first', v.column2, 0 FROM (VALUES",
  ];
  const values = toInsert.map(
    (n, i) =>
      `  ('${n.name.replace(/'/g, "''")}', '${n.source}')${i === toInsert.length - 1 ? "" : ","}`
  );
  lines.push(...values);
  lines.push(") AS v");
  lines.push(
    "WHERE NOT EXISTS (",
    "  SELECT 1 FROM pakistani_names p",
    "  WHERE p.name = v.column1 COLLATE NOCASE AND p.name_type = 'first'",
    ");"
  );
  return lines.join("\n") + "\n";
}

// ---------------------------------------------------------------------------
// PART 2: drugs, via the two raw JSONL files in the HF drug registry dataset.
// ---------------------------------------------------------------------------

function parseJsonl(text) {
  return text
    .split("\n")
    .map((l) => l.trim())
    .filter(Boolean)
    .map((l) => JSON.parse(l));
}

async function fetchDrugFiles() {
  const base = `https://huggingface.co/datasets/${DRUG_REGISTRY}/resolve/main/data/processed`;
  const [essentialRaw, registryRaw] = await Promise.all([
    fetchText(`${base}/essential_medicines.jsonl`),
    fetchText(`${base}/drug_registry.jsonl`),
  ]);
  return { essential: parseJsonl(essentialRaw), registry: parseJsonl(registryRaw) };
}

function titleCase(s) {
  return s
    .split(" ")
    .map((w) => (w.length ? w[0].toUpperCase() + w.slice(1) : w))
    .join(" ");
}

function buildGenerics(essentialRows) {
  const generics = [];
  const seen = new Set();
  for (const row of essentialRows) {
    const generic = (row.metadata?.medicine ?? "").trim();
    if (looksLikeJunk(generic)) {
      reject("generic", generic, "too short, has digits, or has markup");
      continue;
    }
    const key = generic.toLowerCase();
    if (seen.has(key)) {
      reject("generic", generic, "duplicate generic name in essential_medicines.jsonl");
      continue;
    }
    const dosageForms = row.metadata?.dosage_forms ?? null;
    const hasForm = dosageForms && dosageForms.trim().length > 0;
    if (!hasForm) {
      reject("generic", generic, "no dosage form/strength info (ambiguous)");
      continue;
    }
    seen.add(key);
    generics.push({
      name: titleCase(generic),
      genericName: generic,
      therapeuticCategory: row.metadata?.therapeutic_category ?? null,
      dosageForms,
    });
  }
  return generics;
}

// Conservative, non-guessing fuzzy match: a brand matches a generic only if a
// whole content word (>=4 letters) of the generic's name appears as a
// substring of the brand name, and exactly one generic reaches the best
// score. Ambiguous or weak matches are left unmatched (generic_name = NULL)
// rather than guessed, because this feeds the pregnancy drug-safety advisory.
function fuzzyMatchGeneric(brandName, generics) {
  const brandLower = brandName.toLowerCase();
  let best = null;
  let bestLen = 0;
  let tie = false;
  for (const g of generics) {
    const words = g.genericName.toLowerCase().split(/\s+/).filter((w) => w.length >= 4);
    for (const w of words) {
      if (brandLower.includes(w) && w.length > bestLen) {
        best = g;
        bestLen = w.length;
        tie = false;
      } else if (brandLower.includes(w) && w.length === bestLen && best && best !== g) {
        tie = true;
      }
    }
  }
  if (!best || tie || bestLen < 4) return null;
  return best;
}

function buildBrands(registryRows, generics) {
  const brands = [];
  const seen = new Set();
  for (const row of registryRows) {
    const name = (row.metadata?.product_name ?? "").trim();
    if (looksLikeJunk(name)) {
      reject("brand", name, "too short, has digits, or has markup");
      continue;
    }
    const key = name.toLowerCase();
    if (seen.has(key)) {
      reject("brand", name, "duplicate brand name (common_drugs.name is UNIQUE)");
      continue;
    }
    seen.add(key);
    const match = fuzzyMatchGeneric(name, generics);
    brands.push({
      name,
      manufacturer: row.metadata?.company ?? null,
      packSize: row.metadata?.pack_size ?? null,
      pricePkr: row.metadata?.price_after_pkr ?? null,
      genericName: match ? match.genericName : null,
      source: match ? "fuzzy-match-unverified" : "hf-drug-registry",
    });
  }
  return brands;
}

function sqlStr(v) {
  if (v === null || v === undefined) return "NULL";
  return `'${String(v).replace(/'/g, "''")}'`;
}

function buildDrugsMigrationSql(generics, brands) {
  const lines = [
    "-- Migration 060: bulk-imported drug generics + branded products",
    "-- Sources:",
    "--   generics: HF 'opendoc-pakistan/pakistan_drug_registry' data/processed/essential_medicines.jsonl",
    "--             (Pakistan National Essential Medicines List, WHO Model List 23rd, 2023)",
    "--   brands:   same dataset, data/processed/drug_registry.jsonl (marketed products, prices)",
    "-- The two files share no key. Brand -> generic links below marked",
    "-- source = 'fuzzy-match-unverified' are a conservative word-overlap guess,",
    "-- NOT a verified pharmacology fact: review before trusting them for the",
    "-- pregnancy drug-safety advisory (pregnancy_category / pregnancy_safe stay",
    "-- NULL/'unknown' for every imported row -- only a clinician should set those).",
    "",
    "ALTER TABLE common_drugs ADD COLUMN source TEXT NOT NULL DEFAULT 'seed';",
    "ALTER TABLE common_drugs ADD COLUMN is_generic_entry INTEGER NOT NULL DEFAULT 0;",
    "ALTER TABLE common_drugs ADD COLUMN therapeutic_category TEXT;",
    "ALTER TABLE common_drugs ADD COLUMN manufacturer TEXT;",
    "ALTER TABLE common_drugs ADD COLUMN pack_size TEXT;",
    "ALTER TABLE common_drugs ADD COLUMN price_pkr REAL;",
    "",
    "CREATE INDEX idx_common_drugs_source ON common_drugs(source);",
    "CREATE INDEX idx_common_drugs_generic_entry ON common_drugs(is_generic_entry, name);",
    "",
    "-- Generics (is_generic_entry = 1)",
    "INSERT OR IGNORE INTO common_drugs",
    "  (name, generic_name, therapeutic_category, is_generic_entry, source)",
    "VALUES",
  ];
  const genericValues = generics.map(
    (g, i) =>
      `  (${sqlStr(g.name)}, ${sqlStr(g.genericName)}, ${sqlStr(g.therapeuticCategory)}, 1, 'hf-essential-medicines')${
        i === generics.length - 1 ? ";" : ","
      }`
  );
  lines.push(...genericValues);
  lines.push("");
  lines.push("-- Branded products (is_generic_entry = 0)");
  lines.push("INSERT OR IGNORE INTO common_drugs");
  lines.push("  (name, generic_name, manufacturer, pack_size, price_pkr, is_generic_entry, source)");
  lines.push("VALUES");
  const brandValues = brands.map(
    (b, i) =>
      `  (${sqlStr(b.name)}, ${sqlStr(b.genericName)}, ${sqlStr(b.manufacturer)}, ${sqlStr(
        b.packSize
      )}, ${b.pricePkr ?? "NULL"}, 0, ${sqlStr(b.source)})${i === brands.length - 1 ? ";" : ","}`
  );
  lines.push(...brandValues);
  return lines.join("\n") + "\n";
}

// ---------------------------------------------------------------------------
// main
// ---------------------------------------------------------------------------

async function main() {
  console.log("Fetching names dataset...");
  const { toInsert: names, fetchedRowCount } = await buildNamesImport();

  console.log("Fetching drug registry dataset...");
  const { essential, registry } = await fetchDrugFiles();
  const generics = buildGenerics(essential);
  const brands = buildBrands(registry, generics);
  const matchedBrands = brands.filter((b) => b.genericName).length;

  writeFileSync(join(ROOT, "src-tauri/src/db/migrations/059_bulk_pakistani_names.sql"), buildNamesMigrationSql(names));
  writeFileSync(join(ROOT, "src-tauri/src/db/migrations/060_bulk_common_drugs.sql"), buildDrugsMigrationSql(generics, brands));

  const rejectedByReason = {};
  for (const r of rejected) {
    rejectedByReason[r.reason] = (rejectedByReason[r.reason] ?? 0) + 1;
  }
  writeFileSync(
    join(OUT_DIR, "rejected.log"),
    rejected.map((r) => `[${r.kind}] "${r.value}" — ${r.reason}`).join("\n") + "\n"
  );

  const summary = {
    names: { fetchedBaseRows: fetchedRowCount, imported: names.length },
    generics: { fetchedRows: essential.length, imported: generics.length },
    brands: { fetchedRows: registry.length, imported: brands.length, matchedToGeneric: matchedBrands },
    totalRejected: rejected.length,
    rejectedByReason,
  };
  writeFileSync(join(OUT_DIR, "summary.json"), JSON.stringify(summary, null, 2));

  console.log(JSON.stringify(summary, null, 2));
  console.log(
    "\nNOTE: targets of 2000+ names / 500+ generics / 3000+ brand pairs from the original brief are NOT reachable from these two real datasets " +
      "(1,119 base names + variants; 398 generics; 321 brands total). See the session summary for why: pakdatakit has no name data, and the " +
      "drug registry's two files share no join key, so brand-generic links above 'fuzzy-match-unverified' were not guessed further."
  );
}

main().catch((err) => {
  console.error("IMPORT FAILED:", err.message);
  process.exit(1);
});
