param(
    [Parameter(Mandatory = $true)]
    [string]$BrokerIp
)

$ErrorActionPreference = "Stop"
$openssl = "C:\Program Files\Git\usr\bin\openssl.exe"
if (-not (Test-Path $openssl)) {
    throw "OpenSSL not found at $openssl (install Git for Windows)."
}

$certDir = "E:\Antigravity\hw827-iot\broker\certs"
$dataDir = "E:\Antigravity\hw827-iot\broker\data"
New-Item -ItemType Directory -Force -Path $certDir, $dataDir | Out-Null

# 1. Local Root CA (embedded in ESP32 + trusted by Rust backend in Phase 4/5)
& $openssl req -x509 -nodes -newkey rsa:2048 -days 3650 `
    -subj "/CN=HW827 Local MQTT CA" `
    -keyout "$certDir\ca.key" `
    -out "$certDir\ca.crt"

# 2. Server cert with SAN for both localhost and your Windows LAN IP (strict TLS verification)
$sanCfg = "$certDir\server_ext.cnf"
Set-Content -Path $sanCfg -Value @"
subjectAltName=IP:$BrokerIp,IP:127.0.0.1,DNS:localhost
extendedKeyUsage=serverAuth
"@

& $openssl req -nodes -newkey rsa:2048 `
    -subj "/CN=$BrokerIp" `
    -keyout "$certDir\server.key" `
    -out "$certDir\server.csr"

& $openssl x509 -req -days 825 `
    -in "$certDir\server.csr" `
    -CA "$certDir\ca.crt" -CAkey "$certDir\ca.key" -CAcreateserial `
    -extfile $sanCfg `
    -out "$certDir\server.crt"

Remove-Item "$certDir\server.csr", $sanCfg -Force
Write-Host "Generated CA + server certs in $certDir for IP $BrokerIp"
