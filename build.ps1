# Builds the native DLLs, the app and the service (Cargo), and packs them into dist\super-airpods.exe.
param(
    [switch]$SkipNative # never build the native DLLs (use .build\native\bin as is)
)
$ErrorActionPreference = 'Stop'

# The product version: app, service and installer. Cargo.toml's [workspace.package] version must match it.
$Version = '0.6.0'

$root = $PSScriptRoot
$build = Join-Path $root '.build'
$shell = (Get-Process -Id $PID).Path

# Child process: the scripts change their environment (MSVC vars) and must not leak it into this session.
function Invoke-Script([string]$Script) {
    & $shell -NoProfile -File (Join-Path $root $Script)
    if ($LASTEXITCODE -ne 0) {
        throw "$Script failed ($LASTEXITCODE)"
    }
}

$cargoToml = Get-Content (Join-Path $root 'Cargo.toml') -Raw
if ($cargoToml -notmatch '(?ms)^\[workspace\.package\][^\[]*?^version\s*=\s*"([^"]+)"') {
    throw 'Cargo.toml has no [workspace.package] version'
}
if ($Matches[1] -ne $Version) {
    throw "Version mismatch: build.ps1 says $Version, Cargo.toml's [workspace.package] says $($Matches[1]). Set both to the same version."
}

$candidates = foreach ($innoVersion in 7, 6) {
    $innoKey = "Microsoft\Windows\CurrentVersion\Uninstall\Inno Setup ${innoVersion}_is1"
    foreach ($key in "HKLM:\SOFTWARE\$innoKey", "HKLM:\SOFTWARE\WOW6432Node\$innoKey", "HKCU:\SOFTWARE\$innoKey") {
        $location = (Get-ItemProperty $key -ErrorAction Ignore).InstallLocation
        if ($location) {
            $location.TrimEnd('\')
        }
    }
    "${env:ProgramFiles(x86)}\Inno Setup $innoVersion"
    "$env:ProgramFiles\Inno Setup $innoVersion"
    "$env:LOCALAPPDATA\Programs\Inno Setup $innoVersion"
}
$innoFiles = 'ISCC.exe', 'Default.isl', 'Languages\Japanese.isl', 'Languages\Korean.isl',
    'Languages\German.isl', 'Languages\French.isl', 'Languages\Spanish.isl', 'Languages\Italian.isl'
$iscc = $null
$incomplete = @()
foreach ($innoDir in ($candidates | Select-Object -Unique)) {
    if (-not (Test-Path -LiteralPath $innoDir -PathType Container)) {
        continue
    }
    $missing = $innoFiles | Where-Object { -not (Test-Path -LiteralPath (Join-Path $innoDir $_) -PathType Leaf) }
    if ($missing) {
        $incomplete += "${innoDir}: missing $($missing -join ', ')"
        continue
    }
    $iscc = Join-Path $innoDir 'ISCC.exe'
    break
}
if (-not $iscc) {
    $details = if ($incomplete) { $incomplete -join "`n" } else { "No installation found. Required files: $($innoFiles -join ', ')" }
    throw "Install or repair Inno Setup 7 or 6 with language files (winget install JRSoftware.InnoSetup).`n$details"
}

$nativeBin = Join-Path $build 'native\bin'
# Loaded at run time from the exe's folder (wair-audio: models\catalog.rs app_dir, codec\ffmpeg.rs).
$dlls = 'avcodec-61.dll', 'avutil-59.dll', 'swresample-5.dll', 'onnxruntime.dll', 'deepfilter.dll', 'rnnoise.dll',
    'webrtc_apm.dll', 'soft_oal.dll', 'wair_openal.dll'
$openalNotices = 'OpenAL-COPYING.txt', 'OpenAL-LICENSE-pffft.txt'
# Mic models, loaded from models\ (models\onnx.rs MODEL_FOLDER); the first ones are downloaded, nsnet2 exported.
$models = 'dpdfnet2_48khz_hr', 'dpdfnet8_48khz_hr', 'fastenhancer48k_t', 'fastenhancer48k_b', 'fastenhancer48k_s',
    'fastenhancer48k_m', 'fastenhancer48k_l', 'gtcrn_simple', 'fevd_gtcrn_spec', 'nsnet2_48k'

if (-not $SkipNative) {
    $native = @(
        @{ Script = 'native\build-openal.ps1'; Outputs = @('soft_oal.dll', 'wair_openal.dll') + $openalNotices },
        @{ Script = 'native\build-ffmpeg.ps1'; Outputs = 'avcodec-61.dll', 'avutil-59.dll', 'swresample-5.dll' },
        @{ Script = 'native\build-rnnoise.ps1'; Outputs = 'rnnoise.dll' },
        @{ Script = 'native\build-deepfilter.ps1'; Outputs = 'deepfilter.dll', 'DeepFilterNet3_onnx.tar.gz' },
        @{ Script = 'native\build-webrtc-apm.ps1'; Outputs = 'webrtc_apm.dll' },
        @{ Script = 'native\fetch-models.ps1'; Outputs = @('onnxruntime.dll') + ($models | Where-Object { $_ -ne 'nsnet2_48k' } | ForEach-Object { "models\$_.onnx" }) },
        # Exports with a pinned venv under .build\native.
        @{ Script = 'native\export-models.ps1'; Outputs = 'models\nsnet2_48k.onnx' }
    )
    foreach ($step in $native) {
        foreach ($output in $step.Outputs) {
            if (-not (Test-Path (Join-Path $nativeBin $output))) {
                Invoke-Script $step.Script
                break
            }
        }
    }
}

# usbip-win2 installer for Setup; downloaded again only when its SHA-256 does not match.
Invoke-Script 'native\fetch-usbip.ps1'

# Offline: the dependencies come from Cargo's cache (run cargo fetch once on a new machine).
$cargo = Get-Command cargo -ErrorAction Ignore
$cargo = if ($cargo) { $cargo.Source } else { Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe' }
if (-not (Test-Path $cargo)) {
    throw 'cargo not found (install Rust from https://rustup.rs)'
}
& $cargo build --release --locked -p wair-app -p wair-service -p wair-cli --manifest-path (Join-Path $root 'Cargo.toml')
if ($LASTEXITCODE -ne 0) {
    throw "cargo build failed ($LASTEXITCODE)"
}
$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $root 'target' }
$release = Join-Path $target 'release'

$publish = Join-Path $build 'publish'
if (Test-Path $publish) {
    Remove-Item $publish -Recurse -Force
}
New-Item -ItemType Directory (Join-Path $publish 'models') | Out-Null

foreach ($exe in 'wair-pods.exe', 'wair-service.exe', 'wair-cli.exe') {
    $path = Join-Path $release $exe
    # build.rs embeds the icon and version only when it finds the Windows SDK's rc.exe; a release must have them.
    $productVersion = (Get-Item $path).VersionInfo.ProductVersion
    if ($productVersion -ne $Version) {
        throw "$exe has no version info $Version (got '$productVersion'): install the Windows SDK (rc.exe) and rebuild"
    }
    Copy-Item $path $publish
}

$staged = @($dlls) + $openalNotices + 'DeepFilterNet3_onnx.tar.gz' + ($models | ForEach-Object { "models\$_.onnx" })
foreach ($file in $staged) {
    $source = Join-Path $nativeBin $file
    if (-not (Test-Path $source)) {
        throw "$source missing (build.ps1 without -SkipNative builds it)"
    }
    Copy-Item $source (Join-Path $publish $file)
}

# Opened from the app's legal page.
Copy-Item (Join-Path $root 'LICENSE') (Join-Path $publish 'LICENSE.txt')
Copy-Item (Join-Path $root 'THIRD-PARTY-NOTICES.txt') $publish

$locales = Join-Path $root 'crates\wair-app\locales'
New-Item -ItemType Directory (Join-Path $publish 'locales') | Out-Null
Copy-Item (Join-Path $locales '*.json') (Join-Path $publish 'locales')

& $iscc /Qp "/DAppVersion=$Version" (Join-Path $root 'installer\wair-pods.iss')
if ($LASTEXITCODE -ne 0) {
    throw "ISCC failed ($LASTEXITCODE)"
}
$setup = Get-Item (Join-Path $root 'dist\super-airpods.exe')
# Clients through 0.5.8 require this exact asset name and URL.
Copy-Item -LiteralPath $setup.FullName -Destination (Join-Path $root 'dist\wair-pods-Setup.exe') -Force
Write-Host "Built $($setup.FullName) ($($setup.Length) bytes)"
