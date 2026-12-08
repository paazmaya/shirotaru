import 'dart:typed_data';

import 'database.dart';

/// Access to the raw session files (plan.md §7.2). `.sbo` files are
/// append-only while recording; imports are stored once.
abstract interface class FileStore {
  /// Appends [bytes], creating the file when needed.
  Future<void> append(String name, Uint8List bytes);

  /// Replaces the whole file.
  Future<void> write(String name, Uint8List bytes);

  /// The whole file, or `null` when it does not exist.
  Future<Uint8List?> read(String name);

  /// Size in bytes; 0 when the file does not exist.
  Future<int> length(String name);

  /// Cuts the file to [length] bytes (crash recovery).
  Future<void> truncate(String name, int length);

  /// Removes the file; no error when it does not exist.
  Future<void> delete(String name);

  /// Bytes used by all files.
  Future<int> totalBytes();
}

/// Keeps files in memory, for tests.
class MemoryFileStore implements FileStore {
  final Map<String, BytesBuilder> _files = {};

  @override
  Future<void> append(String name, Uint8List bytes) async {
    (_files[name] ??= BytesBuilder(copy: true)).add(bytes);
  }

  @override
  Future<void> write(String name, Uint8List bytes) async {
    _files[name] = BytesBuilder(copy: true)..add(bytes);
  }

  @override
  Future<Uint8List?> read(String name) async => _files[name]?.toBytes();

  @override
  Future<int> length(String name) async => _files[name]?.length ?? 0;

  @override
  Future<void> truncate(String name, int length) async {
    final all = _files[name]?.toBytes();
    if (all == null || length >= all.length) return;
    _files[name] = BytesBuilder(copy: true)..add(all.sublist(0, length));
  }

  @override
  Future<void> delete(String name) async {
    _files.remove(name);
  }

  @override
  Future<int> totalBytes() async =>
      _files.values.fold<int>(0, (sum, f) => sum + f.length);
}

/// Stores files as chunked rows in the database. It works on every platform;
/// on the web it is the fallback when the origin private file system is not
/// available (plan.md §7.2) and, until that is wired up, the only store.
class DriftFileStore implements FileStore {
  /// Creates the store over [db].
  DriftFileStore(this._db);

  final AppDatabase _db;

  @override
  Future<void> append(String name, Uint8List bytes) =>
      _db.appendBlob(name, bytes);

  @override
  Future<void> write(String name, Uint8List bytes) =>
      _db.replaceBlob(name, bytes);

  @override
  Future<Uint8List?> read(String name) async {
    final chunks = await _db.blobChunks(name);
    if (chunks.isEmpty) return null;
    final out = BytesBuilder(copy: false);
    chunks.forEach(out.add);
    return out.toBytes();
  }

  @override
  Future<int> length(String name) async =>
      (await _db.blobChunks(name)).fold<int>(0, (n, c) => n + c.length);

  @override
  Future<void> truncate(String name, int length) async {
    final all = await read(name);
    if (all == null || length >= all.length) return;
    await _db.replaceBlob(name, Uint8List.sublistView(all, 0, length));
  }

  @override
  Future<void> delete(String name) => _db.deleteBlob(name);

  @override
  Future<int> totalBytes() => _db.blobBytes();
}
