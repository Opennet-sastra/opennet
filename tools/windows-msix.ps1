# Packs the built Windows app into an MSIX for the Microsoft Store.
#
#   tools/windows-msix.ps1 -Out dist/opennet.msix          # Store package (unsigned: the Store signs it)
#   tools/windows-msix.ps1 -Out dist/test.msix -Test       # test identity, for a local install
#
# Run after `dx build --platform desktop --release` with OPENNET_STORE_BUILD=1.
# The Store identity comes from packaging/windows/store-identity.json
# (docs/microsoft-store.md says where to find the values).
param(
  [Parameter(Mandatory)] [string] $Out,
  [switch] $Test
)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
$pkg = Join-Path $root 'packaging/windows'

if ($Test) {
  $id = @{ name = 'opennet.test'; publisher = 'CN=opennet-test'; publisherDisplayName = 'opennet test' }
} else {
  $id = Get-Content "$pkg/store-identity.json" -Raw | ConvertFrom-Json
  if (-not ($id.name -and $id.publisher -and $id.publisherDisplayName)) {
    throw 'packaging/windows/store-identity.json is empty: copy the values from Partner Center (docs/microsoft-store.md)'
  }
}

# The Store keeps the fourth number for itself: it must be 0.
$version = (Select-String -Path "$root/Cargo.toml" -Pattern '^version = "(\d+\.\d+\.\d+)"' | Select-Object -First 1).Matches[0].Groups[1].Value + '.0'

$app = Join-Path $root 'target/dx/opennet/release/windows/app'
if (-not (Test-Path "$app/opennet.exe")) { throw "no opennet.exe in ${app}: run dx build first" }
# A clean Windows has no Visual C++ runtime; the exe must not ask for it.
$exe = [Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes("$app/opennet.exe"))
if ($exe -match '(?i)vcruntime140\.dll') { throw 'opennet.exe needs vcruntime140.dll: build with RUSTFLAGS=-C target-feature=+crt-static' }

$stage = Join-Path $root 'target/msix'
if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
New-Item $stage -ItemType Directory | Out-Null
Copy-Item "$app/*" $stage -Recurse
New-Item "$stage/Assets" -ItemType Directory -Force | Out-Null
Copy-Item "$pkg/Assets/*" "$stage/Assets"

$xml = Get-Content "$pkg/AppxManifest.xml" -Raw
$values = @{ NAME = $id.name; PUBLISHER = $id.publisher; PUBLISHER_DISPLAY_NAME = $id.publisherDisplayName; VERSION = $version }
foreach ($k in $values.Keys) { $xml = $xml.Replace("{{$k}}", [Security.SecurityElement]::Escape($values[$k])) }
[IO.File]::WriteAllText("$stage/AppxManifest.xml", $xml)

$sdk = Get-ChildItem "${env:ProgramFiles(x86)}/Windows Kits/10/bin/10.*/x64/makeappx.exe" |
  Sort-Object { [version]$_.Directory.Parent.Name } | Select-Object -Last 1
if (-not $sdk) { throw 'Windows SDK (makeappx.exe) not found' }
$bin = $sdk.DirectoryName

# resources.pri: lets Windows pick the icon size that fits.
$cfg = Join-Path $root 'target/priconfig.xml'
& "$bin/makepri.exe" createconfig /cf $cfg /dq en-us /o
if ($LASTEXITCODE) { throw 'makepri createconfig failed' }
& "$bin/makepri.exe" new /pr $stage /cf $cfg /mn "$stage/AppxManifest.xml" /of "$stage/resources.pri" /o
if ($LASTEXITCODE) { throw 'makepri new failed' }

New-Item (Split-Path $Out -Parent) -ItemType Directory -Force | Out-Null
& "$bin/makeappx.exe" pack /d $stage /p $Out /o
if ($LASTEXITCODE) { throw 'makeappx pack failed' }

if ($Test) {
  $cert = New-SelfSignedCertificate -Type Custom -Subject $id.publisher -KeyUsage DigitalSignature `
    -FriendlyName 'opennet test' -CertStoreLocation Cert:\CurrentUser\My `
    -TextExtension @('2.5.29.37={text}1.3.6.1.5.5.7.3.3', '2.5.29.19={text}')
  & "$bin/signtool.exe" sign /fd SHA256 /sha1 $cert.Thumbprint $Out
  if ($LASTEXITCODE) { throw 'signtool failed' }
  Export-Certificate -Cert $cert -FilePath "$Out.cer" | Out-Null
}
Write-Host "$Out  ($version, $([math]::Round((Get-Item $Out).Length / 1MB, 1)) MB)"
