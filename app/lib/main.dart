import 'dart:async';

import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_web_plugins/url_strategy.dart';
import 'package:shared_preferences/shared_preferences.dart';

import 'app.dart';
import 'core/bridge/rust_bridge.dart';
import 'core/logging/diagnostics_log.dart';
import 'core/storage/connection.dart';
import 'core/storage/database.dart';
import 'core/storage/file_store_factory.dart';
import 'core/storage/preferences.dart';
import 'core/storage/providers.dart';
import 'core/storage/session_repository.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  // Path URLs on the web; the host serves index.html for every path.
  usePathUrlStrategy();

  final log = DiagnosticsLog();
  final previousOnError = FlutterError.onError;
  FlutterError.onError = (details) {
    log.error('flutter', details.exceptionAsString(), details.exception);
    previousOnError?.call(details);
  };
  PlatformDispatcher.instance.onError = (error, stack) {
    log.error('platform', 'Unhandled error', error);
    return kReleaseMode;
  };

  final prefs = await SharedPreferences.getInstance();
  final db = AppDatabase(openAppConnection());
  final files = await createFileStore(db);
  final bridge = await loadRustBridge(
    onFailure: (message, error) => log.error('bridge', message, error),
  );
  // Sessions deleted just before the app closed have run out of undo time.
  await LocalSessionRepository(db, files).collectGarbage();

  runApp(
    ProviderScope(
      overrides: [
        diagnosticsLogProvider.overrideWithValue(log),
        appDatabaseProvider.overrideWithValue(db),
        fileStoreProvider.overrideWithValue(files),
        preferencesStoreProvider.overrideWithValue(
          SharedPreferencesStore(prefs),
        ),
        rustBridgeProvider.overrideWithValue(bridge),
      ],
      child: const ShirotaruApp(),
    ),
  );
}
