# Fetches the AMD files FSR 3 frame generation needs (about 30 MB) from AMD's own GitHub (the FidelityFX SDK,
# GPUOpen-LibrariesAndSDKs/FidelityFX-SDK) into a fidelityfx folder: by default amd-sdk\FidelityFX\bin here
# (git-ignored), where `victory.exe play` looks for them; `victory get-fsr` names one under
# %LOCALAPPDATA%\victory. They are AMD's, under AMD's licence (saved beside them: read it); this repository does
# not carry them, so each person gets them from AMD directly. Each file is checked against the SHA-256 of the
# copy this fork was tested with, and the game loads them only with AMD's valid signature.
#
# GitHub answers raw.githubusercontent.com with 403 on some networks (rate limits, a blocked host, a proxy that
# rewrites it), so the same file is asked for through three addresses in turn; each try's HTTP status is named in
# the error if all of them fail. `-Source` (or VICTORY_FSR_SOURCE) names a mirror of the Kits\FidelityFX folder
# and replaces the list.
param(
    [string]$Tag = 'v2.4.0',
    [string]$To = '',
    [string]$Source = ''
)
$ProgressPreference = 'SilentlyContinue'
[Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
$bin = if ($To) { $To } else { Join-Path (Resolve-Path (Join-Path $PSScriptRoot '..')).Path 'amd-sdk\FidelityFX\bin' }
$repo = 'GPUOpen-LibrariesAndSDKs/FidelityFX-SDK'
if (-not $Source) { $Source = [Environment]::GetEnvironmentVariable('VICTORY_FSR_SOURCE') }
$sources = if ($Source) {
    @($Source.TrimEnd('/'))
} else {
    @(
        "https://raw.githubusercontent.com/$repo/$Tag/Kits/FidelityFX",
        "https://github.com/$repo/raw/$Tag/Kits/FidelityFX",
        "https://cdn.jsdelivr.net/gh/$repo@$Tag/Kits/FidelityFX"
    )
}
# What the game loads, and the SHA-256 of the copies tested (FidelityFX SDK v2.4.0).
$files = [ordered]@{
    'amd_fidelityfx_loader_dx12.dll'          = 'E2191D3C0828BE45EB8AFFD4E3EC0378F2293ADC345B772A7170EDCF3B021ECB'
    'amd_fidelityfx_framegeneration_dx12.dll' = 'E6843252F58B0341A0D80F6A20BC0D840643EE95BC48C22CAC08745344577BB6'
}

function Get-Sha256([string]$Path) {
    # .NET, not Get-FileHash: a start whose PATH has no System32 (another
    # program's launcher, a stripped environment) has no such cmdlet.
    $sha = [System.Security.Cryptography.SHA256]::Create()
    try {
        $stream = [System.IO.File]::OpenRead($Path)
        try { return ([BitConverter]::ToString($sha.ComputeHash($stream)) -replace '-', '') }
        finally { $stream.Dispose() }
    } finally { $sha.Dispose() }
}

function Host-Of([string]$Url) {
    try { return ([Uri]$Url).Host } catch { return $Url }
}

# One file, through each source in turn. The bytes already on disk are kept between tries of the
# same source (a slow line that drops carries on), and dropped when the source changes.
function Get-File([string]$Rel, [string]$To) {
    New-Item -ItemType Directory -Force (Split-Path $To) | Out-Null
    $part = "$To.part"
    $mark = "$To.part.src"
    # Windows' own curl, by its full path: a start whose PATH has no System32
    # still finds it, and it gives up on a stalled connection (Invoke-WebRequest
    # can wait for ever).
    $curl = Join-Path $env:SystemRoot 'System32\curl.exe'
    $tried = @()
    foreach ($s in $sources) {
        $url = "$s/$Rel"
        $here = Host-Of $url
        $resume = $false
        if ((Test-Path $part) -and (Test-Path $mark)) {
            $was = (Get-Content -LiteralPath $mark -Raw).Trim()
            if ($was -eq $s) { $resume = $true } else { Remove-Item $part -ErrorAction SilentlyContinue }
        }
        Set-Content -LiteralPath $mark -Value $s -NoNewline -ErrorAction SilentlyContinue
        Write-Host ("  {0} from {1}{2}" -f $Rel, $here, $(if ($resume) { ' (carrying on)' } else { '' }))
        if (Test-Path $curl) {
            $curlArgs = @('--location', '--silent', '--show-error', '--connect-timeout', '20', '--max-time', '900',
                '--retry', '2', '--retry-delay', '2', '--output', $part, '--write-out', '%{http_code}')
            if ($resume) { $curlArgs += @('--continue-at', '-') }
            $curlArgs += $url
            $code = & $curl @curlArgs 2>&1
            $code = "$code".Trim()
            if ($LASTEXITCODE -eq 0 -and ($code -eq '200' -or $code -eq '206')) {
                Remove-Item -LiteralPath $mark -ErrorAction SilentlyContinue
                return $part
            }
            $tried += "$here http=$code"
        } else {
            try {
                # No curl: start over (Invoke-WebRequest cannot resume) and give it a generous timeout.
                Remove-Item $part -ErrorAction SilentlyContinue
                Invoke-WebRequest -Uri $url -OutFile $part -UseBasicParsing -TimeoutSec 900 -ErrorAction Stop
                Remove-Item -LiteralPath $mark -ErrorAction SilentlyContinue
                return $part
            } catch {
                $tried += "$here $($_.Exception.Message)"
            }
        }
        if (-not (Test-Path $part) -or (Get-Item $part).Length -eq 0) {
            Remove-Item $part -ErrorAction SilentlyContinue
        }
    }
    $kept = ''
    if ((Test-Path $part) -and (Get-Item $part).Length -gt 0) {
        $kept = " (kept $([math]::Round((Get-Item $part).Length / 1MB, 1)) MB to resume)"
    }
    throw "could not get $Rel$kept; every address failed: $($tried -join '; ')"
}

Write-Host "AMD FSR 3 frame generation (FidelityFX SDK $Tag), from github.com/$repo (about 30 MB):"
New-Item -ItemType Directory -Force $bin | Out-Null
foreach ($name in $files.Keys) {
    $to = Join-Path $bin $name
    if ((Test-Path $to) -and (Get-Sha256 $to) -eq $files[$name]) {
        Write-Host "  $name already there"
        continue
    }
    $part = Get-File "signedbin/$name" $to
    $hash = Get-Sha256 $part
    if ($hash -ne $files[$name]) {
        Remove-Item $part -Force
        throw "$name is not the file this build was tested with (SHA-256 $hash); not kept"
    }
    Move-Item $part $to -Force
    $len = (Get-Item $to).Length
    Write-Host ("  {0}  {1}" -f $name, $(if ($len -ge 1MB) { '{0:N1} MB' -f ($len / 1MB) } else { '{0:N0} KB' -f ($len / 1KB) }))
}
try {
    $lic = Get-File "docs/license.md" (Join-Path $bin 'amd-fidelityfx-license.md')
    Move-Item $lic (Join-Path $bin 'amd-fidelityfx-license.md') -Force
    Write-Host "  licence: $(Join-Path $bin 'amd-fidelityfx-license.md')"
} catch { Write-Host "  (AMD's licence text could not be fetched: $($_.Exception.Message))" }
Write-Host ''
Write-Host 'Done. They are used from the next start.'
