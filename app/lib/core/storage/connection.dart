import 'package:drift/drift.dart';
import 'package:drift_flutter/drift_flutter.dart';

/// Opens the database for the platform: native SQLite on a phone or desktop,
/// SQLite WASM on OPFS or IndexedDB in the browser (plan.md §14.3). The two
/// web files live in `web/`.
QueryExecutor openAppConnection() => driftDatabase(
  name: 'shirotaru',
  web: DriftWebOptions(
    sqlite3Wasm: Uri.parse('sqlite3.wasm'),
    driftWorker: Uri.parse('drift_worker.js'),
  ),
);
