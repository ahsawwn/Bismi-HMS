import type { ImportPatientRow } from "../schemas/patientHistorySchema";

/** RFC 4180 rows: quoted fields may hold commas, quotes and line breaks. */
export function parseCsv(text: string): string[][] {
  const source = text.replace(/^﻿/, "");
  const rows: string[][] = [];
  let row: string[] = [];
  let cell = "";
  let quoted = false;
  for (let index = 0; index < source.length; index += 1) {
    const char = source[index];
    if (quoted) {
      if (char !== '"') cell += char;
      else if (source[index + 1] === '"') {
        cell += '"';
        index += 1;
      } else quoted = false;
    } else if (char === '"' && cell === "") quoted = true;
    else if (char === ",") {
      row.push(cell);
      cell = "";
    } else if (char === "\n") {
      rows.push([...row, cell.replace(/\r$/, "")]);
      row = [];
      cell = "";
    } else cell += char;
  }
  if (cell !== "" || row.length > 0) rows.push([...row, cell.replace(/\r$/, "")]);
  return rows;
}

const REQUIRED = ["name", "cnic", "phone", "gender", "age"] as const;
const COLUMNS = [...REQUIRED, "address", "notes"] as const;
export const IMPORT_HEADER: string[] = [...COLUMNS];

/**
 * Maps a CSV with a header row (any column order) to import rows. Excel turns
 * long CNICs into 3.52E+12 and drops a phone's leading zero; the zero is put
 * back, the CNIC cannot be, so the server reports that row.
 */
export function toImportRows(text: string): ImportPatientRow[] {
  const [header = [], ...body] = parseCsv(text);
  const names = header.map((name) => name.trim().toLowerCase());
  const missing = REQUIRED.filter((column) => !names.includes(column));
  if (missing.length > 0) {
    throw new Error(`The first row must name these columns: ${missing.join(", ")}`);
  }
  const at = (row: string[], column: string) => (row[names.indexOf(column)] ?? "").trim();
  return body
    .map((row, index) => ({
      line: index + 2,
      name: at(row, "name"),
      cnic: at(row, "cnic"),
      phone: at(row, "phone"),
      gender: at(row, "gender"),
      age: at(row, "age"),
      address: names.includes("address") ? at(row, "address") : "",
      notes: names.includes("notes") ? at(row, "notes") : "",
    }))
    .filter((row) => COLUMNS.some((column) => row[column] !== ""));
}
