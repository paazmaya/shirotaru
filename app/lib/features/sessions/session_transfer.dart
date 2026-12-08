import 'dart:convert';

import 'package:drift/drift.dart' show Value;
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:shirotaru_bridge/shirotaru_bridge.dart' as core;
import 'package:uuid/uuid.dart';

import '../../core/bridge/rust_bridge.dart';
import '../../core/files/file_service.dart';
import '../../core/logging/diagnostics_log.dart';
import '../../core/storage/database.dart';
import '../../core/storage/file_store.dart';
import '../../core/storage/providers.dart';
import '../about/about_screens.dart' show appVersion;

/// What became of one imported file.
enum ImportStatus {
  /// Stored as a new session.
  added,

  /// A session with the same id is already on this device; left as it is.
  alreadyHere,

  /// Could not be read.
  failed,
}

/// The outcome of importing one file (or one CSV with its metadata file).
class ImportResult {
  /// Creates a result.
  const ImportResult({
    required this.fileName,
    required this.status,
    this.sessionId,
    this.approximate = false,
    this.schemaV1 = false,
    this.error,
    this.errorLine,
  });

  /// The file the user chose.
  final String fileName;

  /// What happened.
  final ImportStatus status;

  /// The stored session, when there is one.
  final String? sessionId;

  /// No metadata: the replay is approximate.
  final bool approximate;

  /// A v1 file: gyro only.
  final bool schemaV1;

  /// Why it failed.
  final String? error;

  /// One-based CSV line of a malformed row, when known.
  final int? errorLine;
}

/// Imports CSV and ZIP files into the local store and exports sessions again.
class SessionTransfer {
  /// Creates the service.
  SessionTransfer({
    required this._bridge,
    required this._db,
    required this._files,
    required this._log,
    DateTime Function()? clock,
    String Function()? newId,
  }) : _clock = clock ?? DateTime.now,
       _newId = newId ?? (() => const Uuid().v4());

  final RustBridge _bridge;
  final AppDatabase _db;
  final FileStore _files;
  final DiagnosticsLog _log;
  final DateTime Function() _clock;
  final String Function() _newId;

  /// Groups [picked] into imports: every ZIP alone, every CSV with the metadata
  /// file that belongs to it (`<name>_meta.json`, or the only JSON file when
  /// there is exactly one CSV).
  static List<({PickedFile main, PickedFile? meta})> group(
    List<PickedFile> picked,
  ) {
    final csvs = picked.where((f) => f.extension == 'csv').toList();
    final jsons = picked.where((f) => f.extension == 'json').toList();
    final used = <PickedFile>{};
    final out = <({PickedFile main, PickedFile? meta})>[];
    for (final f in picked) {
      if (f.extension == 'zip') out.add((main: f, meta: null));
    }
    for (final csv in csvs) {
      final stem = csv.name.substring(0, csv.name.length - 4);
      PickedFile? meta;
      for (final j in jsons) {
        if (!used.contains(j) &&
            (j.name == '${stem}_meta.json' || j.name == '$stem.json')) {
          meta = j;
          break;
        }
      }
      if (meta == null && csvs.length == 1 && jsons.length == 1) {
        meta = jsons.single;
      }
      if (meta != null) used.add(meta);
      out.add((main: csv, meta: meta));
    }
    return out;
  }

  /// Imports every group in [picked]. A failing file never stops the others.
  Future<List<ImportResult>> importFiles(List<PickedFile> picked) async {
    final results = <ImportResult>[];
    for (final item in group(picked)) {
      results.add(await _importOne(item.main, item.meta));
    }
    for (final j in picked.where((f) => f.extension == 'json')) {
      final paired = group(picked).any((g) => g.meta == j);
      if (!paired) {
        results.add(
          ImportResult(
            fileName: j.name,
            status: ImportStatus.failed,
            error: 'A metadata file needs its CSV file next to it.',
          ),
        );
      }
    }
    return results;
  }

  Future<ImportResult> _importOne(PickedFile main, PickedFile? meta) async {
    try {
      final imported = await _bridge.importSession(
        bytes: main.bytes,
        metaJson: meta == null ? null : utf8.decode(meta.bytes),
        newUuid: _newId(),
      );
      if (await _db.sessionById(imported.sessionId) != null) {
        return ImportResult(
          fileName: main.name,
          status: ImportStatus.alreadyHere,
          sessionId: imported.sessionId,
          approximate: imported.approximate,
          schemaV1: imported.schemaV1,
        );
      }
      final rawName = '${imported.sessionId}.${imported.canonicalExtension}';
      await _files.write(rawName, imported.canonicalBytes);
      final started = imported.startedAt == null
          ? null
          : DateTime.tryParse(imported.startedAt!);
      final now = _clock();
      await _db.upsertSession(
        SessionsCompanion.insert(
          id: imported.sessionId,
          startedAt: (started ?? now).millisecondsSinceEpoch,
          name: Value(imported.name),
          notes: Value(imported.notes),
          durationMs: Value((imported.durationS * 1000).round()),
          timingSnapshotJson: Value(imported.timingSnapshotJson),
          scoringSnapshotJson: Value(imported.scoringSnapshotJson),
          calibrationJson: Value(imported.calibrationJson),
          firmwareVersion: Value(imported.firmwareVersion),
          gapCount: Value(imported.gapCount),
          importedAt: Value(now.millisecondsSinceEpoch),
          referenceUuid: Value(imported.referenceUuid),
          savedScoresJson: Value(imported.savedScoresJson),
          approximateReplay: Value(imported.approximate),
          rawFile: Value(rawName),
          deletedAt: const Value(null),
        ),
      );
      _log.info('import', 'Imported ${main.name} as ${imported.sessionId}');
      return ImportResult(
        fileName: main.name,
        status: ImportStatus.added,
        sessionId: imported.sessionId,
        approximate: imported.approximate,
        schemaV1: imported.schemaV1,
      );
    } on core.BridgeError catch (e) {
      final (message, line) = switch (e) {
        core.BridgeError_Import(:final message, :final line) => (message, line),
        _ => (e.toString(), null),
      };
      _log.warning('import', '${main.name}: $message');
      return ImportResult(
        fileName: main.name,
        status: ImportStatus.failed,
        error: message,
        errorLine: line,
      );
    } on FormatException catch (e) {
      return ImportResult(
        fileName: main.name,
        status: ImportStatus.failed,
        error: e.message,
      );
    }
  }

  /// Builds the file to share for [session], in [format].
  Future<core.ExportedFile> buildExport(
    Session session,
    core.ExportFormat format,
  ) async {
    final raw = session.rawFile.isEmpty
        ? null
        : await _files.read(session.rawFile);
    if (raw == null) {
      throw const core.BridgeError.export_('The session file is missing.');
    }
    final handle = await _bridge.openSession(sessionId: session.id, bytes: raw);
    final summary = handle.summary();
    final startedAt = summary.startedAt.isNotEmpty
        ? summary.startedAt
        : isoWithOffset(DateTime.fromMillisecondsSinceEpoch(session.startedAt));
    final file = handle.export(
      format,
      core.ExportMeta(
        sessionId: session.id,
        name: session.name,
        notes: session.notes,
        startedAt: startedAt,
        referenceUuid: session.referenceUuid ?? session.followsId,
        timingSnapshotJson: session.timingSnapshotJson,
        scoringSnapshotJson: session.scoringSnapshotJson,
        savedScoresJson: session.savedScoresJson,
        appVersion: appVersion,
        referencePausesUs: [
          for (final s in summary.referencePauses) (s * 1e6).round(),
        ],
      ),
    );
    handle.dispose();
    return file;
  }
}

/// `2026-12-06T10:00:00+02:00` for a local [time].
String isoWithOffset(DateTime time) {
  final local = time.toLocal();
  final offset = local.timeZoneOffset;
  String two(int v) => v.abs().toString().padLeft(2, '0');
  final sign = offset.isNegative ? '-' : '+';
  final base = local.toIso8601String().split('.').first;
  return '$base$sign${two(offset.inHours)}:${two(offset.inMinutes % 60)}';
}

/// The import and export service.
final sessionTransferProvider = Provider<SessionTransfer>(
  (ref) => SessionTransfer(
    bridge: ref.watch(rustBridgeProvider),
    db: ref.watch(appDatabaseProvider),
    files: ref.watch(fileStoreProvider),
    log: ref.watch(diagnosticsLogProvider),
    clock: ref.watch(clockProvider),
  ),
);

/// Bytes of an exported file's MIME type.
String mimeTypeOf(String fileName) => fileName.endsWith('.zip')
    ? 'application/zip'
    : fileName.endsWith('.json')
    ? 'application/json'
    : 'text/csv';
