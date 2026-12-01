# Fetch ONNX Runtime for Android into .ort/android/<abi>/libonnxruntime.so.
#
# build.rs links this file into Android builds, and `dx` then packages it into
# the APK (jniLibs), which is what makes captcha auto-solve work on phones.
#
# Usage (from the repository root, in PowerShell or cmd):
#   powershell -ExecutionPolicy Bypass -File tools\fetch-ort-android.ps1
#
# Keep $Version / $Sha256 in sync with the `ort-android` recipe in the justfile.
$ErrorActionPreference = 'Stop'

$Version = '1.32.0'
$Sha256  = '8e8dbb412ed4939675a157702f0c1e3621b436a645af7f7244536ac20bfad628'
$Abis    = @('arm64-v8a')   # add 'armeabi-v7a', 'x86_64' for other targets
$Url     = "https://repo1.maven.org/maven2/com/microsoft/onnxruntime/onnxruntime-android/$Version/onnxruntime-android-$Version.aar"

$Root = Split-Path -Parent $PSScriptRoot
$Tmp  = Join-Path ([System.IO.Path]::GetTempPath()) ("ort-android-" + [guid]::NewGuid())
New-Item -ItemType Directory -Path $Tmp | Out-Null
try {
    $Zip = Join-Path $Tmp 'ort.zip'   # an .aar is a zip; Expand-Archive wants .zip
    Write-Host "Downloading onnxruntime-android $Version ..."
    $ProgressPreference = 'SilentlyContinue'
    Invoke-WebRequest -Uri $Url -OutFile $Zip -UseBasicParsing

    $Actual = (Get-FileHash -Algorithm SHA256 $Zip).Hash.ToLower()
    if ($Actual -ne $Sha256) { throw "SHA-256 mismatch for $Url`n expected $Sha256`n got      $Actual" }

    Expand-Archive -Path $Zip -DestinationPath (Join-Path $Tmp 'x')
    foreach ($abi in $Abis) {
        $Dest = Join-Path $Root ".ort\android\$abi"
        New-Item -ItemType Directory -Force -Path $Dest | Out-Null
        Copy-Item (Join-Path $Tmp "x\jni\$abi\libonnxruntime.so") $Dest -Force
        Write-Host "ONNX Runtime $Version ($abi) -> $Dest\libonnxruntime.so"
    }
} finally {
    Remove-Item -Recurse -Force $Tmp -ErrorAction SilentlyContinue
}
