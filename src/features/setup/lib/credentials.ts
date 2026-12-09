import type { StaffCredential } from "../schemas/seedSchema";

export const CREDENTIALS_FILENAME = "bismi-credentials.txt";

const HEADERS = ["Username", "Display name", "Role", "Password"];

/** A fixed-width plain-text table (copy and the TXT file use the same text). */
export function credentialsText(rows: StaffCredential[], generatedAt = new Date()): string {
  const cells = rows.map((row) => [row.username, row.displayName, row.role, row.defaultPassword]);
  const widths = HEADERS.map((header, column) =>
    Math.max(header.length, ...cells.map((line) => line[column].length)),
  );
  const line = (values: string[]) => values.map((value, i) => value.padEnd(widths[i])).join("  ").trimEnd();
  return [
    "Bismi Complex Hospital — staff sign-in accounts",
    `Generated ${generatedAt.toLocaleString()}`,
    "Every account must change its password at first sign-in.",
    "",
    line(HEADERS),
    line(widths.map((width) => "-".repeat(width))),
    ...cells.map(line),
    "",
  ].join("\r\n");
}

export function downloadCredentials(rows: StaffCredential[]): void {
  const url = URL.createObjectURL(new Blob([credentialsText(rows)], { type: "text/plain;charset=utf-8" }));
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = CREDENTIALS_FILENAME;
  document.body.appendChild(anchor);
  anchor.click();
  anchor.remove();
  window.setTimeout(() => URL.revokeObjectURL(url), 30_000);
}

function escapeHtml(value: string): string {
  return value.replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);
}

/** One cut-out slip per person, so each staff member gets only their own login. */
function printableHtml(rows: StaffCredential[]): string {
  const slips = rows
    .map(
      (row) => `<section class="slip">
  <h2>Bismi Complex Hospital</h2>
  <p class="name">${escapeHtml(row.displayName)} <span>(${escapeHtml(row.role)})</span></p>
  <table><tr><th>Username</th><td>${escapeHtml(row.username)}</td></tr>
  <tr><th>Temporary password</th><td>${escapeHtml(row.defaultPassword)}</td></tr></table>
  <p class="note">You will be asked to choose your own password the first time you sign in.
  Keep this slip private and destroy it afterwards.</p>
</section>`,
    )
    .join("\n");
  return `<!DOCTYPE html><html><head><meta charset="utf-8"><title>Staff sign-in slips</title>
<style>
  body { font-family: system-ui, sans-serif; margin: 12mm; color: #000; }
  .slip { border: 1px dashed #666; padding: 6mm 8mm; margin-bottom: 6mm; break-inside: avoid; }
  h2 { font-size: 11pt; margin: 0 0 2mm; text-transform: uppercase; letter-spacing: .04em; }
  .name { font-size: 14pt; font-weight: 600; margin: 0 0 3mm; }
  .name span { font-weight: 400; font-size: 10pt; }
  table { border-collapse: collapse; font-size: 12pt; }
  th { text-align: left; font-weight: 400; padding: 1mm 6mm 1mm 0; color: #444; }
  td { font-family: ui-monospace, Consolas, monospace; font-weight: 600; }
  .note { font-size: 9pt; color: #444; margin: 3mm 0 0; }
</style></head><body>${slips}</body></html>`;
}

/** Prints through a hidden iframe: works in the desktop webview and browsers. */
export function printCredentials(rows: StaffCredential[]): void {
  const frame = document.createElement("iframe");
  frame.style.position = "fixed";
  frame.style.width = "0";
  frame.style.height = "0";
  frame.style.border = "0";
  document.body.appendChild(frame);
  const doc = frame.contentDocument;
  if (!doc || !frame.contentWindow) {
    frame.remove();
    throw new Error("Printing is not available here. Use Download TXT instead.");
  }
  doc.open();
  doc.write(printableHtml(rows));
  doc.close();
  frame.contentWindow.focus();
  frame.contentWindow.print();
  window.setTimeout(() => frame.remove(), 60_000);
}
