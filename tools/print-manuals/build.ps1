#requires -Version 5.1
<#
.SYNOPSIS
Builds print-ready HTML (and PDFs when an engine is available) for the
Bismi Complex Hospital staff manuals.

.DESCRIPTION
Reads every Markdown file in docs/manuals, converts it to HTML, applies
tools/print-manuals/print.css, and writes the result to tools/print-manuals/out.
Pandoc is used when installed. Without pandoc a built-in Markdown converter
handles the subset used by these manuals, so the HTML fallback always works.

PDFs are produced only when a PDF engine is available (WeasyPrint,
wkhtmltopdf, or pandoc with XeLaTeX/pdfLaTeX). PDFs are generated output and
must not be committed.

.PARAMETER OutDir
Output folder. Defaults to tools/print-manuals/out.

.PARAMETER SkipPdf
Generate HTML only, even when a PDF engine is available.

.EXAMPLE
pwsh tools/print-manuals/build.ps1

.EXAMPLE
powershell -File tools/print-manuals/build.ps1 -SkipPdf
#>
param(
    [string]$OutDir,
    [switch]$SkipPdf
)

$ErrorActionPreference = 'Stop'

$scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
if ([string]::IsNullOrWhiteSpace($OutDir)) {
    $OutDir = Join-Path $scriptDir 'out'
}
$repoRoot = (Resolve-Path (Join-Path $scriptDir '..\..')).Path
$manualDir = Join-Path $repoRoot 'docs\manuals'
$cssPath = Join-Path $scriptDir 'print.css'
$headerTexPath = Join-Path $scriptDir 'header.tex'

if (-not (Test-Path -LiteralPath $manualDir)) {
    throw "Manual folder not found: $manualDir"
}
if (-not (Test-Path -LiteralPath $cssPath)) {
    throw "Stylesheet not found: $cssPath"
}

New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$css = [System.IO.File]::ReadAllText($cssPath, [System.Text.Encoding]::UTF8)

# ---------------------------------------------------------------------------
# Markdown helpers (fallback when pandoc is not installed)
# ---------------------------------------------------------------------------

function Convert-InlineMarkdown {
    param([string]$Text)

    if ([string]::IsNullOrEmpty($Text)) { return '' }

    $t = [System.Net.WebUtility]::HtmlEncode($Text)
    $t = [regex]::Replace($t, '!\[([^\]]*)\]\(([^)]+)\)', '<img src="$2" alt="$1" />')
    $t = [regex]::Replace($t, '\[([^\]]+)\]\(([^)]+)\)', '<a href="$2">$1</a>')
    $t = [regex]::Replace($t, '\*\*([^*]+)\*\*', '<strong>$1</strong>')
    $t = [regex]::Replace($t, '`([^`]+)`', '<code>$1</code>')
    return $t
}

function Split-TableRow {
    param([string]$Line)

    $t = $Line.Trim()
    if ($t.StartsWith('|')) { $t = $t.Substring(1) }
    if ($t.EndsWith('|')) { $t = $t.Substring(0, $t.Length - 1) }
    return @($t -split '\|')
}

function Test-BlockStart {
    param([string]$Line)

    if ($Line -match '^\s*$') { return $true }
    if ($Line -match '^#{1,6}\s+') { return $true }
    if ($Line -match '^\s*```') { return $true }
    if ($Line -match '^\s*\|') { return $true }
    if ($Line -match '^\s*([-*]|\d+\.)\s+') { return $true }
    if ($Line -match '^\s*>\s?') { return $true }
    if ($Line -match '^\s*---+\s*$') { return $true }
    if ($Line -match '^\s*!\[[^\]]*\]\([^)]+\)\s*$') { return $true }
    return $false
}

function Convert-MarkdownBody {
    param([string[]]$Lines)

    $out = New-Object System.Text.StringBuilder
    $i = 0

    while ($i -lt $Lines.Count) {
        $line = $Lines[$i]

        if ($line -match '^\s*$') { $i++; continue }

        # Fenced code
        if ($line -match '^\s*```') {
            $lang = ($line -replace '^\s*```', '').Trim()
            $i++
            $code = New-Object System.Collections.Generic.List[string]
            while ($i -lt $Lines.Count -and $Lines[$i] -notmatch '^\s*```') {
                $code.Add($Lines[$i]); $i++
            }
            if ($i -lt $Lines.Count) { $i++ }
            $encoded = [System.Net.WebUtility]::HtmlEncode(($code -join "`n"))
            $classAttr = ''
            if ($lang) {
                $safeLang = $lang -replace '[^A-Za-z0-9_-]', ''
                $classAttr = ' class="language-' + $safeLang + '"'
            }
            [void]$out.AppendLine("<pre><code$classAttr>$encoded</code></pre>")
            continue
        }

        # Heading
        if ($line -match '^(#{1,6})\s+(.*)$') {
            $level = $Matches[1].Length
            $text = $Matches[2].Trim() -replace '\s+#+\s*$', ''
            [void]$out.AppendLine("<h$level>" + (Convert-InlineMarkdown $text) + "</h$level>")
            $i++
            continue
        }

        # Horizontal rule
        if ($line -match '^\s*---+\s*$') {
            [void]$out.AppendLine('<hr />')
            $i++
            continue
        }

        # Table
        if ($line -match '^\s*\|' -and ($i + 1) -lt $Lines.Count -and $Lines[$i + 1] -match '^\s*\|[\s:\-\|]+\|\s*$') {
            $header = Split-TableRow $line
            $i += 2
            $rows = New-Object System.Collections.Generic.List[object]
            while ($i -lt $Lines.Count -and $Lines[$i] -match '^\s*\|') {
                $rows.Add((Split-TableRow $Lines[$i]))
                $i++
            }
            [void]$out.AppendLine('<table>')
            [void]$out.AppendLine('<thead><tr>')
            foreach ($cell in $header) {
                [void]$out.AppendLine('<th>' + (Convert-InlineMarkdown $cell.Trim()) + '</th>')
            }
            [void]$out.AppendLine('</tr></thead>')
            [void]$out.AppendLine('<tbody>')
            foreach ($row in $rows) {
                [void]$out.AppendLine('<tr>')
                foreach ($cell in $row) {
                    [void]$out.AppendLine('<td>' + (Convert-InlineMarkdown $cell.Trim()) + '</td>')
                }
                [void]$out.AppendLine('</tr>')
            }
            [void]$out.AppendLine('</tbody></table>')
            continue
        }

        # Standalone image -> figure with caption
        if ($line -match '^\s*!\[([^\]]*)\]\(([^)]+)\)\s*$') {
            $alt = $Matches[1]
            $src = $Matches[2]
            [void]$out.AppendLine(
                '<figure><img src="' + $src + '" alt="' + $alt + '" />' +
                '<figcaption>' + [System.Net.WebUtility]::HtmlEncode($alt) + '</figcaption></figure>'
            )
            $i++
            continue
        }

        # Ordered list
        if ($line -match '^\s*\d+\.\s+') {
            [void]$out.AppendLine('<ol>')
            while ($i -lt $Lines.Count -and $Lines[$i] -match '^\s*\d+\.\s+(.*)$') {
                $item = $Matches[1]
                $i++
                while ($i -lt $Lines.Count -and $Lines[$i] -match '^\s{2,}\S' -and -not (Test-BlockStart $Lines[$i])) {
                    $item += ' ' + $Lines[$i].Trim()
                    $i++
                }
                [void]$out.AppendLine('<li>' + (Convert-InlineMarkdown $item) + '</li>')
            }
            [void]$out.AppendLine('</ol>')
            continue
        }

        # Unordered list
        if ($line -match '^\s*[-*]\s+') {
            [void]$out.AppendLine('<ul>')
            while ($i -lt $Lines.Count -and $Lines[$i] -match '^\s*[-*]\s+(.*)$') {
                $item = $Matches[1]
                $i++
                while ($i -lt $Lines.Count -and $Lines[$i] -match '^\s{2,}\S' -and -not (Test-BlockStart $Lines[$i])) {
                    $item += ' ' + $Lines[$i].Trim()
                    $i++
                }
                [void]$out.AppendLine('<li>' + (Convert-InlineMarkdown $item) + '</li>')
            }
            [void]$out.AppendLine('</ul>')
            continue
        }

        # Blockquote
        if ($line -match '^\s*>\s?(.*)$') {
            $quote = New-Object System.Collections.Generic.List[string]
            while ($i -lt $Lines.Count -and $Lines[$i] -match '^\s*>\s?(.*)$') {
                $quote.Add($Matches[1])
                $i++
            }
            [void]$out.AppendLine('<blockquote><p>' + (Convert-InlineMarkdown ($quote -join ' ')) + '</p></blockquote>')
            continue
        }

        # Paragraph
        $para = New-Object System.Collections.Generic.List[string]
        while ($i -lt $Lines.Count -and -not (Test-BlockStart $Lines[$i])) {
            $para.Add($Lines[$i].Trim())
            $i++
        }
        if ($para.Count -eq 0) {
            $para.Add($line.Trim())
            $i++
        }
        [void]$out.AppendLine('<p>' + (Convert-InlineMarkdown ($para -join ' ')) + '</p>')
    }

    return $out.ToString()
}

function Resolve-AssetPaths {
    param([string]$Html, [string]$BaseDir)

    $evaluator = {
        param($match)
        $src = $match.Groups[1].Value
        if ($src -match '^(https?:|data:|file:)') { return $match.Value }
        $candidate = Join-Path $BaseDir ($src -replace '/', '\')
        if (Test-Path -LiteralPath $candidate) {
            $absolute = (Resolve-Path -LiteralPath $candidate).Path
            $uri = ([System.Uri]$absolute).AbsoluteUri
            return 'src="' + $uri + '"'
        }
        return $match.Value
    }

    return [regex]::Replace($Html, 'src="([^"]+)"', $evaluator)
}

function Get-ManualTitle {
    param([string[]]$Lines, [string]$Fallback)

    foreach ($line in $Lines) {
        if ($line -match '^#\s+(.+)$') {
            return ($Matches[1].Trim() -replace '[`*_]', '')
        }
    }
    return $Fallback
}

function New-HtmlDocument {
    param(
        [string]$Title,
        [string]$Body,
        [string]$Css,
        [switch]$Combined
    )

    $encodedTitle = [System.Net.WebUtility]::HtmlEncode($Title)
    $main = if ($Combined) { "<main>`n$Body`n</main>" } else { "<main class=`"manual`">`n$Body`n</main>" }

    return @"
<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<title>$encodedTitle</title>
<style>
$Css
</style>
</head>
<body>
$main
</body>
</html>
"@
}

# ---------------------------------------------------------------------------
# Tools
# ---------------------------------------------------------------------------

$pandoc = Get-Command pandoc -ErrorAction SilentlyContinue
$weasyprint = Get-Command weasyprint -ErrorAction SilentlyContinue
$wkhtmltopdf = Get-Command wkhtmltopdf -ErrorAction SilentlyContinue
$xelatex = Get-Command xelatex -ErrorAction SilentlyContinue
$pdflatex = Get-Command pdflatex -ErrorAction SilentlyContinue

$pdfEngine = 'none'
if ($weasyprint) { $pdfEngine = 'weasyprint' }
elseif ($wkhtmltopdf) { $pdfEngine = 'wkhtmltopdf' }
elseif ($pandoc -and $xelatex) { $pdfEngine = 'xelatex' }
elseif ($pandoc -and $pdflatex) { $pdfEngine = 'pdflatex' }

Write-Host "Bismi Complex Hospital - manual build" -ForegroundColor Cyan
Write-Host "  Source : $manualDir"
Write-Host "  Output : $OutDir"
Write-Host "  Pandoc : $(if ($pandoc) { 'yes' } else { 'no - using built-in Markdown fallback' })"
Write-Host "  PDF    : $(if ($SkipPdf) { 'skipped by flag' } elseif ($pdfEngine -eq 'none') { 'no engine - HTML only' } else { $pdfEngine })"
Write-Host ""

$files = Get-ChildItem -LiteralPath $manualDir -Filter '*.md' -File | Sort-Object Name
if ($files.Count -eq 0) {
    throw "No Markdown files found in $manualDir"
}

$combined = New-Object System.Text.StringBuilder
$results = New-Object System.Collections.Generic.List[object]
$utf8 = New-Object System.Text.UTF8Encoding($false)

foreach ($file in $files) {
    $markdown = [System.IO.File]::ReadAllText($file.FullName, [System.Text.Encoding]::UTF8)
    $lines = $markdown -split "\r?\n"
    $title = Get-ManualTitle -Lines $lines -Fallback $file.BaseName

    $usedPandoc = $false
    $body = $null

    if ($pandoc) {
        try {
            $pandocOutput = & $pandoc.Source $file.FullName --from=gfm --to=html5 --wrap=none 2>$null
            if ($LASTEXITCODE -eq 0 -and $pandocOutput) {
                $body = ($pandocOutput -join "`n")
                $usedPandoc = $true
            }
        } catch {
            $body = $null
        }
    }

    if (-not $body) {
        $body = Convert-MarkdownBody -Lines $lines
    }

    $body = Resolve-AssetPaths -Html $body -BaseDir $manualDir

    $html = New-HtmlDocument -Title $title -Body $body -Css $css
    $htmlName = [System.IO.Path]::GetFileNameWithoutExtension($file.Name) + '.html'
    $htmlPath = Join-Path $OutDir $htmlName
    [System.IO.File]::WriteAllText($htmlPath, $html, $utf8)

    [void]$combined.AppendLine('<section class="manual">')
    [void]$combined.AppendLine($body)
    [void]$combined.AppendLine('</section>')

    $pdfPath = $null
    $pdfNote = 'not requested'

    if (-not $SkipPdf) {
        if ($pdfEngine -eq 'none') {
            $pdfNote = 'no engine'
        }
        else {
            $pdfPath = Join-Path $OutDir ([System.IO.Path]::GetFileNameWithoutExtension($file.Name) + '.pdf')
            $pdfNote = 'ok'
            try {
                if ($pdfEngine -eq 'weasyprint') {
                    & $weasyprint.Source $htmlPath $pdfPath 2>$null | Out-Null
                }
                elseif ($pdfEngine -eq 'wkhtmltopdf') {
                    & $wkhtmltopdf.Source --quiet --enable-local-file-access --page-size A4 `
                        --margin-top 20mm --margin-bottom 20mm --margin-left 20mm --margin-right 20mm `
                        --header-center 'Bismi Complex Hospital' --header-font-size 9 `
                        --footer-center 'Page [page] of [topage]' --footer-font-size 8 `
                        $htmlPath $pdfPath 2>$null | Out-Null
                }
                elseif ($pdfEngine -eq 'xelatex' -or $pdfEngine -eq 'pdflatex') {
                    & $pandoc.Source $file.FullName --from=gfm --to=pdf "--pdf-engine=$pdfEngine" `
                        "--include-in-header=$headerTexPath" -V geometry:margin=2cm -V fontsize=10pt `
                        -o $pdfPath 2>$null | Out-Null
                }

                if ($LASTEXITCODE -ne 0 -or -not (Test-Path -LiteralPath $pdfPath)) {
                    $pdfNote = 'failed'
                    $pdfPath = $null
                }
            }
            catch {
                $pdfNote = 'failed'
                $pdfPath = $null
            }
        }
    }

    $results.Add([pscustomobject]@{
        Manual = $file.Name
        Title = $title
        Html = $htmlName
        Pdf = if ($pdfPath) { [System.IO.Path]::GetFileName($pdfPath) } else { '-' }
        Source = if ($usedPandoc) { 'pandoc' } else { 'fallback' }
        PdfStatus = $pdfNote
    })

    $status = if ($pdfNote -eq 'ok') { 'HTML + PDF' } elseif ($SkipPdf) { 'HTML' } else { "HTML ($pdfNote)" }
    Write-Host ("  {0,-32} {1}" -f $file.Name, $status)
}

$combinedHtml = New-HtmlDocument -Title 'Bismi Complex Hospital - Staff Operation Manuals' -Body $combined.ToString() -Css $css -Combined
$combinedPath = Join-Path $OutDir 'all-manuals.html'
[System.IO.File]::WriteAllText($combinedPath, $combinedHtml, $utf8)

Write-Host ""
Write-Host "Generated files:" -ForegroundColor Green
foreach ($result in $results) {
    $kind = if ($result.Pdf -ne '-') { 'HTML + PDF' } else { 'HTML' }
    Write-Host ("  {0,-34} {1,-12} {2}" -f $result.Html, $kind, $result.Source)
}
Write-Host "  all-manuals.html                   HTML         combined"
Write-Host ""
Write-Host "Combined HTML: $combinedPath"
Write-Host ""
Write-Host "Open any .html file and print with A4, 2 cm margins." -ForegroundColor Cyan
Write-Host "PDFs are generated output; do not commit them." -ForegroundColor DarkYellow
