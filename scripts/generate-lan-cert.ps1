param(
  [string]$Domain = "bismi.local",
  [int]$ValidDays = 825,
  [string]$TlsDir,
  [string[]]$IpAddress
)

# Creates a private LAN CA plus a server certificate for the embedded Axum
# server. Only ca.crt is shared with staff/doctor devices; ca.key stays on the
# host so certificates can be renewed. Works on Windows PowerShell 5.1 (.NET
# Framework), where the newer ExportCertificatePem API is unavailable.
$ErrorActionPreference = "Stop"

function New-DerLength {
  param([int]$Length)
  if ($Length -lt 128) { return [byte[]]@([byte]$Length) }
  $bytes = @()
  $value = $Length
  while ($value -gt 0) {
    $bytes = @([byte]($value -band 0xff)) + $bytes
    $value = $value -shr 8
  }
  return [byte[]]@([byte](0x80 -bor $bytes.Count)) + [byte[]]$bytes
}

function New-DerElement {
  param([byte]$Tag, [byte[]]$Content)
  return [byte[]]@($Tag) + (New-DerLength $Content.Length) + $Content
}

function New-DerInteger {
  param([byte[]]$Value)
  $trimmed = $Value
  while ($trimmed.Length -gt 1 -and $trimmed[0] -eq 0) {
    $trimmed = $trimmed[1..($trimmed.Length - 1)]
  }
  if (($trimmed[0] -band 0x80) -ne 0) { $trimmed = [byte[]]@(0) + $trimmed }
  return New-DerElement 0x02 ([byte[]]$trimmed)
}

function Read-DerLength {
  param([byte[]]$Der, [int]$Offset, [ref]$HeaderLength)
  $first = $Der[$Offset]
  $HeaderLength.Value = 1
  if (($first -band 0x80) -eq 0) { return [int]$first }
  $count = $first -band 0x7f
  $HeaderLength.Value = 1 + $count
  $value = 0
  for ($i = 0; $i -lt $count; $i++) {
    $value = ($value -shl 8) -bor $Der[$Offset + 1 + $i]
  }
  return [int]$value
}

function Read-DerInteger {
  param([byte[]]$Der, [ref]$Offset)
  if ($Der[$Offset.Value] -ne 0x02) { throw "Expected a DER INTEGER at offset $($Offset.Value)" }
  $Offset.Value = $Offset.Value + 1
  $header = 0
  $length = Read-DerLength $Der $Offset.Value ([ref]$header)
  $Offset.Value = $Offset.Value + $header
  $value = [byte[]]$Der[$Offset.Value..($Offset.Value + $length - 1)]
  while ($value.Length -gt 1 -and $value[0] -eq 0) {
    $value = $value[1..($value.Length - 1)]
  }
  $Offset.Value = $Offset.Value + $length
  return $value
}

function Get-PemBody {
  param([string]$Path)
  $text = [IO.File]::ReadAllText($Path)
  return ($text -replace "-----BEGIN [^-]+-----", "" -replace "-----END [^-]+-----", "" -replace "\s", "")
}

function Export-CertificatePem {
  param($Certificate)
  $base64 = [Convert]::ToBase64String(
    $Certificate.Export([System.Security.Cryptography.X509Certificates.X509ContentType]::Cert),
    [Base64FormattingOptions]::InsertLineBreaks)
  return "-----BEGIN CERTIFICATE-----`n$base64`n-----END CERTIFICATE-----`n"
}

function Import-CertificatePem {
  param([string]$Path)
  return [System.Security.Cryptography.X509Certificates.X509Certificate2]::new([Convert]::FromBase64String((Get-PemBody $Path)))
}

function Export-RsaPkcs1Pem {
  param([System.Security.Cryptography.RSA]$Key)
  $p = $Key.ExportParameters($true)
  $content = @()
  $content += New-DerInteger ([byte[]]@(0))
  $content += New-DerInteger $p.Modulus
  $content += New-DerInteger $p.Exponent
  $content += New-DerInteger $p.D
  $content += New-DerInteger $p.P
  $content += New-DerInteger $p.Q
  $content += New-DerInteger $p.DP
  $content += New-DerInteger $p.DQ
  $content += New-DerInteger $p.InverseQ
  $der = New-DerElement 0x30 ([byte[]]$content)
  $base64 = [Convert]::ToBase64String($der, [Base64FormattingOptions]::InsertLineBreaks)
  return "-----BEGIN RSA PRIVATE KEY-----`n$base64`n-----END RSA PRIVATE KEY-----`n"
}

function Import-RsaPkcs1Pem {
  param([string]$Path)
  $der = [Convert]::FromBase64String((Get-PemBody $Path))
  if ($der[0] -ne 0x30) { throw "$Path is not a PKCS#1 RSA key" }
  $header = 0
  [void](Read-DerLength $der 1 ([ref]$header))
  $offset = 1 + $header
  [void](Read-DerInteger $der ([ref]$offset)) # version
  $p = New-Object System.Security.Cryptography.RSAParameters
  $p.Modulus = Read-DerInteger $der ([ref]$offset)
  $p.Exponent = Read-DerInteger $der ([ref]$offset)
  $p.D = Read-DerInteger $der ([ref]$offset)
  $p.P = Read-DerInteger $der ([ref]$offset)
  $p.Q = Read-DerInteger $der ([ref]$offset)
  $p.DP = Read-DerInteger $der ([ref]$offset)
  $p.DQ = Read-DerInteger $der ([ref]$offset)
  $p.InverseQ = Read-DerInteger $der ([ref]$offset)
  $rsa = [System.Security.Cryptography.RSACryptoServiceProvider]::new(2048)
  $rsa.ImportParameters($p)
  return $rsa
}

if (-not $TlsDir) {
  $TlsDir = Join-Path $env:APPDATA "bismi-complex-hospital\tls"
}
New-Item -ItemType Directory -Force -Path $TlsDir | Out-Null

$caCertPath = Join-Path $TlsDir "ca.crt"
$caKeyPath = Join-Path $TlsDir "ca.key"
$caPfxPath = Join-Path $TlsDir "ca.pfx"
$serverCertPath = Join-Path $TlsDir "cert.pem"
$serverKeyPath = Join-Path $TlsDir "key.pem"

$notBefore = [DateTimeOffset]::UtcNow.AddDays(-1)
$notAfter = [DateTimeOffset]::UtcNow.AddDays($ValidDays)
$sha256 = [System.Security.Cryptography.HashAlgorithmName]::SHA256
$pkcs1 = [System.Security.Cryptography.RSASignaturePadding]::Pkcs1

if ((Test-Path $caCertPath) -and (Test-Path $caKeyPath) -and (Test-Path $caPfxPath)) {
  $ca = [System.Security.Cryptography.X509Certificates.X509Certificate2]::new(
    [IO.File]::ReadAllBytes($caPfxPath), "",
    [System.Security.Cryptography.X509Certificates.X509KeyStorageFlags]::Exportable)
  $notBefore = [DateTimeOffset]$ca.NotBefore
  $notAfter = [DateTimeOffset]$ca.NotAfter
  Write-Host "Reusing existing CA: $caCertPath"
} else {
  $caKey = [System.Security.Cryptography.RSACryptoServiceProvider]::new(2048)
  $caRequest = [System.Security.Cryptography.X509Certificates.CertificateRequest]::new(
    "CN=Bismi Complex Hospital LAN CA", $caKey, $sha256, $pkcs1)
  $caRequest.CertificateExtensions.Add(
    [System.Security.Cryptography.X509Certificates.X509BasicConstraintsExtension]::new($true, $false, 0, $true))
  $caRequest.CertificateExtensions.Add(
    [System.Security.Cryptography.X509Certificates.X509KeyUsageExtension]::new(
      ([System.Security.Cryptography.X509Certificates.X509KeyUsageFlags]::KeyCertSign -bor
       [System.Security.Cryptography.X509Certificates.X509KeyUsageFlags]::CrlSign), $true))
  $ca = $caRequest.CreateSelfSigned($notBefore, $notAfter)
  $ca.PrivateKey = $caKey
  [IO.File]::WriteAllText($caCertPath, (Export-CertificatePem $ca))
  [IO.File]::WriteAllText($caKeyPath, (Export-RsaPkcs1Pem $caKey))
  [IO.File]::WriteAllBytes($caPfxPath, $ca.Export([System.Security.Cryptography.X509Certificates.X509ContentType]::Pfx, ""))
  Write-Host "Created LAN CA. Distribute this file to every device: $caCertPath"
}

$serverKey = [System.Security.Cryptography.RSACryptoServiceProvider]::new(2048)
$request = [System.Security.Cryptography.X509Certificates.CertificateRequest]::new(
  "CN=$Domain", $serverKey, $sha256, $pkcs1)

$san = [System.Security.Cryptography.X509Certificates.SubjectAlternativeNameBuilder]::new()
$san.AddDnsName($Domain)
$san.AddDnsName("localhost")
$addresses = @()
if ($IpAddress) {
  $addresses = $IpAddress
} else {
  $addresses = Get-NetIPAddress -AddressFamily IPv4 -ErrorAction SilentlyContinue |
    Where-Object { $_.IPAddress -ne "127.0.0.1" -and $_.PrefixOrigin -ne "WellKnown" } |
    Select-Object -ExpandProperty IPAddress
}
foreach ($address in @($addresses) + @("127.0.0.1")) {
  try { $san.AddIpAddress([System.Net.IPAddress]::Parse($address)) } catch { }
}
$request.CertificateExtensions.Add($san.Build())
$request.CertificateExtensions.Add(
  [System.Security.Cryptography.X509Certificates.X509BasicConstraintsExtension]::new($false, $false, 0, $true))
$request.CertificateExtensions.Add(
  [System.Security.Cryptography.X509Certificates.X509KeyUsageExtension]::new(
    ([System.Security.Cryptography.X509Certificates.X509KeyUsageFlags]::DigitalSignature -bor
     [System.Security.Cryptography.X509Certificates.X509KeyUsageFlags]::KeyEncipherment), $true))
$eku = [System.Security.Cryptography.OidCollection]::new()
[void]$eku.Add([System.Security.Cryptography.Oid]::new("1.3.6.1.5.5.7.3.1"))
$request.CertificateExtensions.Add(
  [System.Security.Cryptography.X509Certificates.X509EnhancedKeyUsageExtension]::new($eku, $false))

$serverCert = $request.Create($ca, $notBefore, $notAfter, [Guid]::NewGuid().ToByteArray())
[IO.File]::WriteAllText($serverCertPath, (Export-CertificatePem $serverCert))
[IO.File]::WriteAllText($serverKeyPath, (Export-RsaPkcs1Pem $serverKey))

Write-Host "Server certificate: $serverCertPath"
Write-Host "Server private key: $serverKeyPath"
Write-Host "Restart the hospital app, then open https://$Domain`:3777/login"
Write-Host "Keep ca.key private. Renew with: .\scripts\generate-lan-cert.ps1 -ValidDays 825"
