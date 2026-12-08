# Builds the web assets of the app that `flutter build web` does not produce
# (plan.md §14.3 and Phase 3). Run it once before `flutter build web` or
# `flutter run -d chrome`; the results are git-ignored.
#
#   app/web/drift_worker.js         compiled from app/web/drift_worker.dart
#   app/web/sqlite3.wasm            downloaded; the release must match the
#                                   `sqlite3` version in pubspec.lock and its
#                                   SHA-256 is checked below
#   app/web/pkg/shirotaru_bridge*   the Rust core as WebAssembly
#                                   (flutter_rust_bridge_codegen build-web;
#                                   needs wasm-pack, wasm-bindgen-cli and a
#                                   nightly toolchain with rust-src)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$web = Join-Path $root 'app/web'
$sqliteVersion = '3.9.3'
$sqliteSha256 = 'e7451780e78c56ff864fe9317a0fbcd6aeb2e8de3beba7f5efd963202f7ec3d9'

Push-Location (Join-Path $root 'app')
try {
  dart compile js -O4 web/drift_worker.dart -o web/drift_worker.js
} finally { Pop-Location }

$wasm = Join-Path $web 'sqlite3.wasm'
$hash = if (Test-Path $wasm) { (Get-FileHash $wasm -Algorithm SHA256).Hash.ToLower() } else { '' }
if ($hash -ne $sqliteSha256) {
  $url = "https://github.com/simolus3/sqlite3.dart/releases/download/sqlite3-$sqliteVersion/sqlite3.wasm"
  Invoke-WebRequest -Uri $url -OutFile $wasm
  $hash = (Get-FileHash $wasm -Algorithm SHA256).Hash.ToLower()
  if ($hash -ne $sqliteSha256) { throw "sqlite3.wasm hash mismatch: $hash" }
}

# The tool appends `pkg` to the output folder and resolves it relative to the
# Rust crate, so build into a scratch folder with an absolute path and copy.
$scratch = Join-Path ([IO.Path]::GetTempPath()) 'shirotaru_wasm'
if (Test-Path $scratch) { Remove-Item -Recurse -Force $scratch }
Push-Location (Join-Path $root 'packages/shirotaru_bridge')
try {
  flutter_rust_bridge_codegen build-web --release --output $scratch
} finally { Pop-Location }
$pkg = Join-Path $web 'pkg'
New-Item -ItemType Directory -Force $pkg | Out-Null
Get-ChildItem $scratch -Recurse -Include 'shirotaru_bridge.js', 'shirotaru_bridge_bg.wasm' |
  Copy-Item -Destination $pkg -Force
Write-Host 'web assets are up to date'
