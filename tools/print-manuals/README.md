# Manual print pipeline

Converts the Markdown manuals in `docs/manuals/` into print-ready HTML, and into
PDF when a PDF engine is installed.

## Requirements

- Windows PowerShell 5.1 or PowerShell 7 (`pwsh`).
- Optional: [pandoc](https://pandoc.org/) for accurate Markdown conversion.
- Optional, for PDF: one of
  - WeasyPrint (`weasyprint` on `PATH`),
  - wkhtmltopdf (`wkhtmltopdf` on `PATH`),
  - XeLaTeX or pdfLaTeX with pandoc.

Without pandoc the script uses a built-in converter for the Markdown features used in
these manuals: headings, paragraphs, ordered and unordered lists, tables, fenced code,
blockquotes, links, bold text, inline code, and screenshot images.

## Build

```powershell
# From the repository root
powershell -File tools/print-manuals/build.ps1

# PowerShell 7
pwsh tools/print-manuals/build.ps1

# HTML only, even if a PDF engine exists
pwsh tools/print-manuals/build.ps1 -SkipPdf
```

Output goes to `tools/print-manuals/out/`:

- one HTML file per manual,
- `all-manuals.html` with every manual separated by a page break,
- one PDF per manual when an engine is available.

The output folder and all PDFs are ignored by git. Never commit generated output.

## Print settings

The stylesheet `print.css` sets:

- A4 paper,
- 2 cm margins on all sides,
- a running header with `Bismi Complex Hospital` and the manual title,
- a footer with `Page X of Y`, the version, and the document set name,
- page breaks before each manual in the combined file,
- table headers repeated across pages and rows kept together.

Open any generated HTML file in a browser and choose **Print**. Use A4 paper, default
scale, and 2 cm margins. The PDF path applies the same layout directly.

### Browser note

The `@page` margin boxes that draw the header and the `Page X of Y` footer are
supported by WeasyPrint and other print engines. Some browsers ignore them and use
their own header/footer settings. If a browser does not show the CSS header, enable the
browser's header and footer options, or use the PDF output.

## Screenshot placeholders

Manual images point at `docs/manuals/screenshots/placeholder.png`. Replace a
placeholder by saving a real screenshot in that folder and editing the Markdown source.
The build script resolves image paths to absolute `file://` URLs, so screenshots appear
in both the HTML and the PDF without copying files into `out/`.

## Safety

- Do not add patient data to screenshots.
- Do not commit `out/` or any `.pdf`.
- Keep `print.css` and `header.tex` under version control.
