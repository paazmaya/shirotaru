// Source of web/drift_worker.js, the shared worker that owns the SQLite WASM
// database. Rebuild it with tool/build_web_assets.ps1 whenever `drift` is
// upgraded.
import 'package:drift/wasm.dart';

void main() => WasmDatabase.workerMainForOpen();
