# PDF template verification

pdfme templates are editable in **Settings → Templates**. They do not replace the
`printpdf` builders until a kind has been compared side by side and explicitly flipped.
New installs start every kind on `printpdf` (`017_pdf_engine_per_kind.sql`) except
`lab_report_a4` (`026_lab_signatory.sql`), so an unverified template cannot reach staff.

## Generate the two halves

1. `node scripts/verify-pdf-templates.mjs` writes the pdfme side to
   `artifacts/pdf-verification/<kind>.pdf` using each template's sample data.
2. In the app, print the same document with the current Rust engine and save it beside
   the generated file as `<kind>-rust.pdf`. The matching command is in the table below.
3. Open both PDFs and check: paper size, margins, header fields, all rows/amounts,
   wrapping of long patient names, page count, and thermal width for 80 mm slips.
4. When the pair matches, change that kind's **Engine** to `pdfme` in Settings → Templates.
   Only that kind changes; every other kind stays on `printpdf`.
5. Record the date and reviewer in the table. To roll back, set the engine back to
   `printpdf` — no template data is deleted.

## Kinds

| Kind | Rust command / screen | Verified | Reviewer |
| --- | --- | --- | --- |
| `token_80mm` | `generate_token_slip` · New visit / queue slip |  |  |
| `invoice_80mm` | `generate_invoice_receipt` · Visit detail |  |  |
| `invoice_a4` | `generate_invoice_pdf` · Invoice dialog |  |  |
| `invoice_a4_half` | `generate_invoice_document` (half-a4) · Visit detail |  |  |
| `prescription_a4` | Prescription print request · Print inbox |  |  |
| `lab_report_a4` | Lab report print request · Print inbox | 2026-12-02 on screen; letterhead pending |  |
| `day_book_a4` | `generate_day_book_report` · Reports |  |  |
| `shift_closing_a4` | `generate_shift_report` · Reports |  |  |
| `payroll_slip_a4` | `generate_payslip_report` · Payroll |  |  |
| `payroll_summary_a4` | `generate_payroll_summary_report` · Payroll |  |  |
| `external_lab_a4` | External lab print request · Print inbox |  |  |

Print-request documents other than the lab report (prescription, external lab) keep the Rust engine
until their data providers are wired; they contain clinical detail that must not be
replaced by sample values. Reports without a template (daily, monthly, doctor
performance, expense, visit packet) also stay on the Rust engine.
