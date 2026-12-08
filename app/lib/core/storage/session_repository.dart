import 'dart:async';
import 'dart:typed_data';

import 'database.dart';
import 'file_store.dart';

/// How long a deleted session can be brought back (plan.md §7.2).
const Duration undoWindow = Duration(seconds: 10);

/// Where sessions come from. A session URL is `/sessions/<uuid>` whoever owns
/// it, so a cloud-backed implementation can be added later without changing
/// any route (decision D18); [LocalSessionRepository] is the only one now.
abstract interface class SessionRepository {
  /// The visible sessions matching [query].
  Stream<List<Session>> watch(SessionQuery query);

  /// One visible session; emits `null` when it does not exist (here).
  Stream<Session?> watchOne(String id);

  /// One visible session.
  Future<Session?> get(String id);

  /// Changes the name.
  Future<void> rename(String id, String name);

  /// Changes the notes.
  Future<void> setNotes(String id, String notes);

  /// Hides the session. It is purged after [undoWindow] unless
  /// [undoDelete] is called.
  Future<void> delete(String id);

  /// Brings a just-deleted session back.
  Future<void> undoDelete(String id);

  /// Purges rows whose undo window has passed, with their files.
  Future<void> collectGarbage();

  /// The raw bytes of a session's file.
  Future<Uint8List?> readRaw(Session session);

  /// Number of visible sessions.
  Future<int> count();

  /// Removes every session, preset and file.
  Future<void> deleteAll();

  /// Bytes used by raw files.
  Future<int> storageBytes();
}

/// Sessions in the local database and file store.
class LocalSessionRepository implements SessionRepository {
  /// Creates the repository.
  LocalSessionRepository(this._db, this._files, {DateTime Function()? clock})
    : _clock = clock ?? DateTime.now;

  final AppDatabase _db;
  final FileStore _files;
  final DateTime Function() _clock;
  final Map<String, Timer> _purgeTimers = {};

  int get _nowMs => _clock().millisecondsSinceEpoch;

  @override
  Stream<List<Session>> watch(SessionQuery query) => _db.watchSessions(query);

  @override
  Stream<Session?> watchOne(String id) => _db.watchSession(id);

  @override
  Future<Session?> get(String id) => _db.sessionById(id);

  @override
  Future<void> rename(String id, String name) => _db.setSessionName(id, name);

  @override
  Future<void> setNotes(String id, String notes) =>
      _db.setSessionNotes(id, notes);

  @override
  Future<void> delete(String id) async {
    await _db.softDeleteSession(id, _nowMs);
    _purgeTimers[id]?.cancel();
    _purgeTimers[id] = Timer(undoWindow + const Duration(milliseconds: 50), () {
      _purgeTimers.remove(id);
      unawaited(collectGarbage());
    });
  }

  @override
  Future<void> undoDelete(String id) async {
    _purgeTimers.remove(id)?.cancel();
    await _db.restoreSession(id);
  }

  @override
  Future<void> collectGarbage() async {
    final cutoff = _nowMs - undoWindow.inMilliseconds;
    final files = await _db.purgeDeleted(cutoff);
    for (final f in files) {
      await _files.delete(f);
    }
  }

  @override
  Future<Uint8List?> readRaw(Session session) =>
      session.rawFile.isEmpty ? Future.value() : _files.read(session.rawFile);

  @override
  Future<int> count() => _db.sessionCount();

  @override
  Future<void> deleteAll() async {
    for (final t in _purgeTimers.values) {
      t.cancel();
    }
    _purgeTimers.clear();
    for (final f in await _db.deleteAllData()) {
      await _files.delete(f);
    }
  }

  @override
  Future<int> storageBytes() => _files.totalBytes();
}
