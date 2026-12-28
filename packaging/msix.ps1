param([Parameter(Mandatory)][string]$Payload)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path -LiteralPath $Payload).Path
$makeappx = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\makeappx.exe" |
    Sort-Object { [version]$_.Directory.Parent.Name } -Descending | Select-Object -First 1
if (!$makeappx) { throw 'Install the Windows SDK with MakeAppx.' }

[xml]$manifest = Get-Content "$PSScriptRoot/AppxManifest.xml" -Raw
$identity = $manifest.Package.Identity
$values = @($env:STORE_PACKAGE_NAME, $env:STORE_PUBLISHER, $env:STORE_PUBLISHER_DISPLAY_NAME)
$count = @($values | Where-Object { ![string]::IsNullOrWhiteSpace($_) }).Count
if ($count -eq 3) {
    $identity.SetAttribute('Name', $env:STORE_PACKAGE_NAME)
    $identity.SetAttribute('Publisher', $env:STORE_PUBLISHER)
    $manifest.Package.Properties.PublisherDisplayName = $env:STORE_PUBLISHER_DISPLAY_NAME
    if ($env:STORE_DISPLAY_NAME) {
        $manifest.Package.Properties.DisplayName = $env:STORE_DISPLAY_NAME
        $manifest.Package.Applications.Application.VisualElements.SetAttribute('DisplayName', $env:STORE_DISPLAY_NAME)
    }
} elseif ($count -ne 0 -or $env:STORE_DISPLAY_NAME) {
    throw 'Incomplete Store identity. Set all three required Actions variables listed in README.md.'
} else {
    Write-Warning 'Validation only. No Store package will be uploaded.'
}
$build = [int]$env:GITHUB_RUN_NUMBER
if ($build -lt 1 -or $build -gt 65535) { throw 'Expected GITHUB_RUN_NUMBER in 1..65535' }
$identity.SetAttribute('Version', "1.0.$build.0")
$manifest.Save((Join-Path $root 'AppxManifest.xml'))

Add-Type -AssemblyName System.Drawing
$assets = New-Item -ItemType Directory -Path "$root/Assets" -Force
$icon = [System.Drawing.Image]::FromFile((Resolve-Path 'assets/noctave.png').Path)
try {
    foreach ($entry in @{StoreLogo=50; Square44=44; Square150=150}.GetEnumerator()) {
        $size = [int]$entry.Value
        $image = [System.Drawing.Bitmap]::new($icon, $size, $size)
        try { $image.Save("$assets/$($entry.Key).png", [System.Drawing.Imaging.ImageFormat]::Png) }
        finally { $image.Dispose() }
    }
} finally { $icon.Dispose() }

$msix = Join-Path $PWD 'target/Noctave-x64.msix'
& $makeappx.FullName pack /o /d $root /p $msix
if ($LASTEXITCODE) { throw 'MakeAppx pack failed' }
$check = Join-Path $env:RUNNER_TEMP 'Noctave unpacked'
& $makeappx.FullName unpack /o /p $msix /d $check
if ($LASTEXITCODE) { throw 'MakeAppx unpack failed' }
$env:Path = "$env:SystemRoot\System32;$env:SystemRoot"
$run = Start-Process "$check/bin/noctave.exe" -WorkingDirectory $env:RUNNER_TEMP -ArgumentList '--poster','--snapshot','msix-test.png' -Wait -PassThru
if ($run.ExitCode -or !(Test-Path "$env:RUNNER_TEMP/msix-test.png")) { throw 'Unpacked app failed startup' }
if ($count -eq 3) { 'ready=true' >> $env:GITHUB_OUTPUT }
