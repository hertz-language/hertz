param(
    [string]$Version = "latest",
    [string]$InstallDir = (Join-Path $env:LOCALAPPDATA "Programs\Hertz\bin")
)

$ErrorActionPreference = "Stop"
$Repository = "hertz-language/hertz"
$Asset = "hz-windows-x86_64.zip"

if ($Version -eq "latest") {
    $Release = Invoke-RestMethod -Headers @{ "User-Agent" = "hz-installer" } -Uri "https://api.github.com/repos/$Repository/releases/latest"
    $Version = $Release.tag_name
}
if (-not $Version.StartsWith("v")) {
    $Version = "v$Version"
}

$BaseUrl = "https://github.com/$Repository/releases/download/$Version"
$TempDir = Join-Path ([System.IO.Path]::GetTempPath()) ("hz-install-" + [guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force -Path $TempDir | Out-Null

try {
    $Archive = Join-Path $TempDir $Asset
    $Checksum = "$Archive.sha256"
    Invoke-WebRequest -Uri "$BaseUrl/$Asset" -OutFile $Archive
    Invoke-WebRequest -Uri "$BaseUrl/$Asset.sha256" -OutFile $Checksum

    $HashOutput = & certutil.exe -hashfile $Archive SHA256
    if ($LASTEXITCODE -ne 0) {
        throw "certutil failed to calculate the downloaded archive SHA-256."
    }
    $Actual = $null
    foreach ($Line in $HashOutput) {
        $Candidate = ($Line -replace '[^0-9a-fA-F]', '').ToLowerInvariant()
        if ($Candidate.Length -eq 64) {
            $Actual = $Candidate
            break
        }
    }
    if (-not $Actual) {
        throw "certutil did not return a valid 64-character SHA-256 digest."
    }
    $Expected = ((Get-Content -Raw $Checksum).Trim() -split '\s+')[0].ToLowerInvariant()
    if ($Expected -ne $Actual) {
        throw "SHA-256 verification failed; refusing to install."
    }

    $Extracted = Join-Path $TempDir "extracted"
    Expand-Archive -LiteralPath $Archive -DestinationPath $Extracted -Force
    $Binary = Join-Path $Extracted "hz.exe"
    if (-not (Test-Path -LiteralPath $Binary)) {
        throw "Release archive does not contain hz.exe."
    }
    $VersionOutput = (& $Binary --version | Out-String).Trim()
    if ($LASTEXITCODE -ne 0 -or $VersionOutput -notmatch [regex]::Escape($Version.TrimStart("v"))) {
        throw "Downloaded hz.exe failed its version smoke test: $VersionOutput"
    }
    Write-Host $VersionOutput

    New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
    Copy-Item -LiteralPath $Binary -Destination (Join-Path $InstallDir "hz.exe") -Force

    $UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
    $PathEntries = @($UserPath -split ";" | Where-Object { $_ })
    if ($PathEntries -notcontains $InstallDir) {
        [Environment]::SetEnvironmentVariable("Path", (($PathEntries + $InstallDir) -join ";"), "User")
        Write-Host "Added $InstallDir to your user PATH. Open a new terminal to use it."
    }
    Write-Host "Installed Hertz $Version to $InstallDir\hz.exe"
}
finally {
    Remove-Item -LiteralPath $TempDir -Recurse -Force -ErrorAction SilentlyContinue
}
