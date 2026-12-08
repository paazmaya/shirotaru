import 'database.dart';
import 'file_store.dart';

/// The browser keeps raw files as chunked rows of the database. The origin
/// private file system (`navigator.storage.getDirectory()`) is the planned
/// first choice; this fallback already works everywhere.
Future<FileStore> createFileStore(AppDatabase db) async => DriftFileStore(db);
