import 'dart:typed_data';

import 'package:file_picker/file_picker.dart';
import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:flutter_riverpod/flutter_riverpod.dart';

/// A file the user chose, already read.
class PickedFile {
  /// Creates a picked file.
  const PickedFile(this.name, this.bytes);

  /// File name with its extension.
  final String name;

  /// Content.
  final Uint8List bytes;

  /// Lower-case extension without the dot, or `''`.
  String get extension {
    final dot = name.lastIndexOf('.');
    return dot < 0 ? '' : name.substring(dot + 1).toLowerCase();
  }
}

/// The platform's file dialogs, behind an interface so tests do not open real
/// ones.
abstract interface class FileService {
  /// Lets the user choose CSV, ZIP and metadata files; empty when cancelled.
  Future<List<PickedFile>> pickImportFiles();

  /// Lets the user choose where to save [bytes]; `false` when cancelled.
  Future<bool> saveFile({
    required String fileName,
    required Uint8List bytes,
    required String mimeType,
  });
}

/// The `file_picker` implementation.
class PlatformFileService implements FileService {
  /// Creates the service.
  const PlatformFileService();

  @override
  Future<List<PickedFile>> pickImportFiles() async {
    final files = await FilePicker.pickFiles(
      type: FileType.custom,
      allowedExtensions: const ['csv', 'zip', 'json'],
    );
    return [for (final f in files) PickedFile(f.name, await f.readAsBytes())];
  }

  @override
  Future<bool> saveFile({
    required String fileName,
    required Uint8List bytes,
    required String mimeType,
  }) async {
    final saved = await FilePicker.saveFile(
      fileName: fileName,
      bytes: bytes,
      mimeType: mimeType,
    );
    // The browser starts a download and reports no location.
    return saved != null || kIsWeb;
  }
}

/// The file dialogs; replaced in tests.
final fileServiceProvider = Provider<FileService>(
  (ref) => const PlatformFileService(),
);
