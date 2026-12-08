import 'dart:async';
import 'dart:convert';

import 'package:drift/drift.dart';
import 'package:drift/native.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_riverpod/misc.dart' show Override;
import 'package:flutter_test/flutter_test.dart';
import 'package:shirotaru_app/app.dart';
import 'package:shirotaru_app/core/bridge/rust_bridge.dart';
import 'package:shirotaru_app/core/logging/diagnostics_log.dart';
import 'package:shirotaru_app/core/platform.dart';
import 'package:shirotaru_app/core/router/router.dart';
import 'package:shirotaru_app/core/storage/database.dart';
import 'package:shirotaru_app/core/storage/file_store.dart';
import 'package:shirotaru_app/core/storage/preferences.dart';
import 'package:shirotaru_app/core/storage/providers.dart';
import 'package:shirotaru_bridge/shirotaru_bridge.dart' as core;

const _loaded = core.CoreVersions(core: '0.1.0', protoMajor: 1, protoMinor: 0);

/// A bridge that has no native library behind it.
class FakeRustBridge implements RustBridge {
  /// Creates the fake; [versions] defaults to a loaded core.
  FakeRustBridge({
    this.versions = const core.CoreVersions(
      core: '0.1.0',
      protoMajor: 1,
      protoMinor: 0,
    ),
    this.onOpen,
    this.onImport,
  });

  /// Answers [openSession]; by default it is not implemented.
  final Future<SessionAnalysis> Function(String sessionId, Uint8List bytes)?
  onOpen;

  /// Answers [importSession]; by default it is not implemented.
  final Future<core.ImportedSession> Function(
    Uint8List bytes,
    String? metaJson,
    String newUuid,
  )?
  onImport;

  @override
  final core.CoreVersions? versions;

  @override
  core.LiveSessionHandle newLiveSession({
    String? calibrationJson,
    core.LiveMode mode = const core.LiveMode.free(),
    int longPressMs = 600,
  }) => throw UnimplementedError();

  @override
  Future<SessionAnalysis> openSession({
    required String sessionId,
    required Uint8List bytes,
    String? metaJson,
  }) => onOpen == null ? throw UnimplementedError() : onOpen!(sessionId, bytes);

  @override
  Future<core.ImportedSession> importSession({
    required Uint8List bytes,
    String? metaJson,
    required String newUuid,
  }) => onImport == null
      ? throw UnimplementedError()
      : onImport!(bytes, metaJson, newUuid);

  @override
  Future<core.SboScanInfo> scanSbo(Uint8List bytes) =>
      throw UnimplementedError();
}

/// The pieces of a running test app that tests inspect.
class TestEnv {
  /// Creates the environment.
  TestEnv({AppPrefs? initial, DateTime Function()? clock})
    : db = AppDatabase(NativeDatabase.memory()),
      files = MemoryFileStore(),
      log = DiagnosticsLog(),
      store = MemoryPreferencesStore(
        initial == null ? null : jsonEncode(initial.toJson()),
      ),
      clock = clock ?? DateTime.now;

  /// The database.
  final AppDatabase db;

  /// Raw files.
  final MemoryFileStore files;

  /// The in-app log.
  final DiagnosticsLog log;

  /// Where preferences are written.
  final MemoryPreferencesStore store;

  /// The clock.
  final DateTime Function() clock;

  /// Closes the database.
  Future<void> dispose() => db.close();

  /// Adds a session row.
  Future<void> addSession(
    String id, {
    String name = '',
    int? startedAt,
    int durationMs = 90000,
    String mode = 'free',
    int gapCount = 0,
    double? accuracy,
    String? followsId,
    String? referenceUuid,
    Uint8List? raw,
    bool approximate = false,
  }) async {
    if (raw != null) await files.write('$id.sbo', raw);
    await db.upsertSession(
      SessionsCompanion.insert(
        id: id,
        startedAt:
            startedAt ?? DateTime(2026, 12, 1, 10).millisecondsSinceEpoch,
        name: Value(name),
        durationMs: Value(durationMs),
        mode: Value(mode),
        gapCount: Value(gapCount),
        accuracySummary: Value(accuracy),
        followsId: Value(followsId),
        referenceUuid: Value(referenceUuid),
        rawFile: Value(raw == null ? '' : '$id.sbo'),
        approximateReplay: Value(approximate),
      ),
    );
  }
}

/// Pumps the whole app on a screen of [size].
Future<void> pumpApp(
  WidgetTester tester,
  TestEnv env, {
  Size size = const Size(400, 800),
  bool web = false,
  String initialLocation = '/',
  List<Override> overrides = const [],
  core.CoreVersions? versions = _loaded,
  bool settle = true,
  RustBridge? bridge,
}) async {
  tester.view.physicalSize = size;
  tester.view.devicePixelRatio = 1;
  addTearDown(tester.view.reset);
  await tester.pumpWidget(
    ProviderScope(
      overrides: [
        diagnosticsLogProvider.overrideWithValue(env.log),
        appDatabaseProvider.overrideWithValue(env.db),
        fileStoreProvider.overrideWithValue(env.files),
        preferencesStoreProvider.overrideWithValue(env.store),
        clockProvider.overrideWithValue(env.clock),
        rustBridgeProvider.overrideWithValue(
          bridge ?? FakeRustBridge(versions: versions),
        ),
        isWebProvider.overrideWithValue(web),
        routerProvider.overrideWith((ref) {
          final router = buildRouter(
            prefs: () => ref.read(prefsProvider),
            onLocation: (l) => scheduleMicrotask(() {
              if (ref.mounted) {
                ref.read(prefsProvider.notifier).setValue(Prefs.lastRoute, l);
              }
            }),
            web: ref.watch(isWebProvider),
            initialLocation: initialLocation,
          );
          ref.onDispose(router.dispose);
          return router;
        }),
        ...overrides,
      ],
      child: const ShirotaruApp(),
    ),
  );
  if (settle) await tester.pumpAndSettle();
}
