$ErrorActionPreference = "Stop"
$env:ANDROID_NDK_HOME = "D:\Tools\android-sdk\ndk\28.2.13676358"
$env:ANDROID_NDK_ROOT = $env:ANDROID_NDK_HOME
Push-Location $PSScriptRoot
try {
    cargo ndk -t arm64-v8a -t x86_64 -o ..\app\src\main\jniLibs build --release -p ysc-android
} finally {
    Pop-Location
}
