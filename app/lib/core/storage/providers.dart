import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../logging/diagnostics_log.dart';
import 'database.dart';
import 'file_store.dart';
import 'preferences.dart';
import 'session_repository.dart';

/// The in-app log; created at start-up so bootstrap problems are kept too.
final diagnosticsLogProvider = Provider<DiagnosticsLog>(
  (ref) => throw UnimplementedError('override diagnosticsLogProvider'),
);

/// The database; overridden at start-up and in tests.
final appDatabaseProvider = Provider<AppDatabase>(
  (ref) => throw UnimplementedError('override appDatabaseProvider'),
);

/// The raw-file store; overridden at start-up and in tests.
final fileStoreProvider = Provider<FileStore>(
  (ref) => throw UnimplementedError('override fileStoreProvider'),
);

/// The preferences document's backing store.
final preferencesStoreProvider = Provider<PreferencesStore>(
  (ref) => throw UnimplementedError('override preferencesStoreProvider'),
);

/// Clock, replaceable in tests.
final clockProvider = Provider<DateTime Function()>((ref) => DateTime.now);

/// Where sessions are read from.
final sessionRepositoryProvider = Provider<SessionRepository>(
  (ref) => LocalSessionRepository(
    ref.watch(appDatabaseProvider),
    ref.watch(fileStoreProvider),
    clock: ref.watch(clockProvider),
  ),
);

/// Debounced writer of the preferences document.
final prefsPersisterProvider = Provider<PrefsPersister>((ref) {
  final persister = PrefsPersister(ref.watch(preferencesStoreProvider));
  ref.onDispose(persister.dispose);
  return persister;
});

/// All settings and global UI state, write-through (plan.md §15.4).
final prefsProvider = NotifierProvider<PrefsController, AppPrefs>(
  PrefsController.new,
);

/// Holds [AppPrefs] and persists every change after a short quiet time.
class PrefsController extends Notifier<AppPrefs> {
  @override
  AppPrefs build() {
    final log = ref.read(diagnosticsLogProvider);
    return loadPrefs(
      ref.read(preferencesStoreProvider),
      onProblem: (m) => log.warning('storage', m),
    );
  }

  /// Sets one value.
  void setValue<T>(PrefKey<T> key, T value) {
    if (state.get(key) == value) return;
    state = state.set(key, value);
    ref.read(prefsPersisterProvider).schedule(state);
  }

  /// Back to defaults for every setting; UI state stays.
  void resetSettings() {
    state = state.resetWhere((k) => !k.uiState);
    ref.read(prefsPersisterProvider).schedule(state);
  }

  /// Forgets last route, filters and dismissed hints; settings stay.
  void clearUiState() {
    state = state.resetWhere((k) => k.uiState);
    ref.read(prefsPersisterProvider).schedule(state);
  }

  /// Writes any pending change now (app paused or hidden).
  Future<void> flush() => ref.read(prefsPersisterProvider).flush();
}
