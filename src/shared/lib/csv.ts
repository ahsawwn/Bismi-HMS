/**
 * RFC 4180 quoting. A leading =,+,-,@ is prefixed so Excel never runs it;
 * plain numbers (a negative amount) are left alone.
 */
function cell(value: string): string {
  const formula = /^[=+\-@]/.test(value) && !/^-?\d+(\.\d+)?$/.test(value);
  const safe = formula ? `'${value}` : value;
  return /[",\r\n]/.test(safe) ? `"${safe.replace(/"/g, '""')}"` : safe;
}

/** BOM so Excel opens UTF-8 names correctly. */
export function toCsv(rows: string[][]): string {
  return `\uFEFF${rows.map((line) => line.map(cell).join(",")).join("\r\n")}\r\n`;
}

export function downloadCsv(filename: string, content: string): void {
  const url = URL.createObjectURL(new Blob([content], { type: "text/csv;charset=utf-8" }));
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = filename;
  document.body.appendChild(anchor);
  anchor.click();
  anchor.remove();
  window.setTimeout(() => URL.revokeObjectURL(url), 30_000);
}
