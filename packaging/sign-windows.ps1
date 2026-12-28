param([Parameter(Mandatory)][string]$Payload, [Parameter(Mandatory)][string]$Version)
$ErrorActionPreference = 'Stop'
if (!$env:WINDOWS_PFX_BASE64 -or !$env:WINDOWS_PFX_PASSWORD) {
    throw 'Configure WINDOWS_PFX_BASE64 and WINDOWS_PFX_PASSWORD before releasing Noctave.'
}
$tool = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\signtool.exe" |
    Sort-Object { [version]$_.Directory.Parent.Name } -Descending | Select-Object -First 1
if (!$tool) { throw 'Windows SDK SignTool is required' }

# Run only on a fresh GitHub-hosted Windows runner.
$pfx = Join-Path $env:RUNNER_TEMP "$(New-Guid).pfx"
$store = "My"
try {
    [IO.File]::WriteAllBytes($pfx, [Convert]::FromBase64String($env:WINDOWS_PFX_BASE64))
    $password = ConvertTo-SecureString $env:WINDOWS_PFX_PASSWORD -AsPlainText -Force
    Remove-Item Env:WINDOWS_PFX_BASE64, Env:WINDOWS_PFX_PASSWORD
    $cert = @()
    $cert = @(Import-PfxCertificate -FilePath $pfx -Password $password -CertStoreLocation "Cert:\CurrentUser\$store" |
        Where-Object HasPrivateKey)
    Remove-Item -LiteralPath $pfx
    if ($cert.Count -ne 1) { throw 'Expected one signing key' }
    $sign = @('sign','/s',$store,'/sha1',$cert[0].Thumbprint,'/fd','SHA256',
              '/tr','http://timestamp.digicert.com','/td','SHA256')
    $files = Get-ChildItem -LiteralPath $Payload -File -Recurse |
        Where-Object Extension -in '.exe','.dll'
    foreach ($file in $files) {
        if ((Get-AuthenticodeSignature -LiteralPath $file.FullName).Status -eq 'Valid') { continue }
        & $tool.FullName @sign $file.FullName
        if ($LASTEXITCODE) { throw "Signing failed for $file" }
    }
    # Inno signs the uninstaller before embedding it, then signs setup.
    $command = '$q' + $tool.FullName + '$q ' + ($sign -join ' ') + ' $f'
    & "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe" "/DPayload=$Payload" "/DVersion=$Version" '/DSignedBuild' "/Snoctave=$command" packaging/windows.iss
    if ($LASTEXITCODE) { throw 'Signed setup compilation failed' }
    & $tool.FullName verify /pa target/dist/Noctave-Setup.exe
    if ($LASTEXITCODE) { throw 'Setup signature verification failed' }
} finally {
    Remove-Item -LiteralPath $pfx -ErrorAction SilentlyContinue
    foreach ($key in $cert) {
        Remove-Item "Cert:\CurrentUser\My\$($key.Thumbprint)" -DeleteKey
    }
}
