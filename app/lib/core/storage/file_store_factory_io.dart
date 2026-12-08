import 'dart:io';
import 'dart:typed_data';

import 'package:path/path.dart' as p;
import 'package:path_provider/path_provider.dart';

import 'database.dart';
import 'file_store.dart';

/// Files in the app-private folder of the platform.
Future<FileStore> createFileStore(AppDatabase db) async {
  final base = await getApplicationSupportDirectory();
  return IoFileStore(Directory(p.join(base.path, 'sessions')));
}

/// Append-only files in a folder (plan.md §7.2, `MobileFileStore`).
class IoFileStore implements FileStore {
  /// Creates the store in [dir].
  IoFileStore(this.dir);

  /// The folder.
  final Directory dir;

  File _file(String name) {
    if (name.contains('/') || name.contains(r'\') || name.contains('..')) {
      throw ArgumentError.value(name, 'name', 'must be a plain file name');
    }
    return File(p.join(dir.path, name));
  }

  Future<File> _ensure(String name) async {
    await dir.create(recursive: true);
    return _file(name);
  }

  @override
  Future<void> append(String name, Uint8List bytes) async {
    final f = await _ensure(name);
    await f.writeAsBytes(bytes, mode: FileMode.append, flush: true);
  }

  @override
  Future<void> write(String name, Uint8List bytes) async {
    final f = await _ensure(name);
    await f.writeAsBytes(bytes, flush: true);
  }

  @override
  Future<Uint8List?> read(String name) async {
    final f = _file(name);
    return await f.exists() ? f.readAsBytes() : null;
  }

  @override
  Future<int> length(String name) async {
    final f = _file(name);
    return await f.exists() ? f.length() : 0;
  }

  @override
  Future<void> truncate(String name, int length) async {
    final f = _file(name);
    if (!await f.exists() || length >= await f.length()) return;
    final handle = await f.open(mode: FileMode.append);
    try {
      await handle.truncate(length);
    } finally {
      await handle.close();
    }
  }

  @override
  Future<void> delete(String name) async {
    final f = _file(name);
    if (await f.exists()) await f.delete();
  }

  @override
  Future<int> totalBytes() async {
    if (!await dir.exists()) return 0;
    var total = 0;
    await for (final e in dir.list()) {
      if (e is File) total += await e.length();
    }
    return total;
  }
}
