# Fetches Inno Setup, the free program that makes the Windows setup, into tools/inno. Nothing is
# installed. One exact version is asked for, and a download that differs in a single bit is refused.
param([string]$To = (Join-Path $PSScriptRoot '../../../tools/inno'))
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$version = '7.1.1'
$sha256 = '116CC1548C861F2F9BB9AEF9B3017ED834E49804B6435853A8B6BA2E8F76BA67'

if (Test-Path "$To/tools/ISCC.exe") { Write-Host 'Inno Setup is already there.'; return }
$file = Join-Path ([IO.Path]::GetTempPath()) "inno-$version.zip"
# The author's own releases are also on NuGet, as an ordinary zip file with another ending.
Invoke-WebRequest "https://api.nuget.org/v3-flatcontainer/tools.innosetup/$version/tools.innosetup.$version.nupkg" -OutFile $file
if ((Get-FileHash $file -Algorithm SHA256).Hash -ne $sha256) {
    Remove-Item $file
    throw 'The downloaded Inno Setup is not the file we expect. It was deleted.'
}
Expand-Archive $file $To -Force
Remove-Item $file
foreach ($name in 'ISCC.exe', 'ISCmplr.dll') {
    $signature = Get-AuthenticodeSignature "$To/tools/$name"
    if ($signature.Status -ne 'Valid' -or $signature.SignerCertificate.Subject -notmatch 'Pyrsys B\.V\.') {
        Remove-Item $To -Recurse
        throw "$name is not signed by the makers of Inno Setup ($($signature.Status)). Everything was deleted."
    }
}
Write-Host "Inno Setup $version is in $To."
