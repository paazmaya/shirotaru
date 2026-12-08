import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:shirotaru_bridge/shirotaru_bridge.dart' as core;

import '../../core/files/file_service.dart';
import '../../core/l10n/generated/app_localizations.dart';
import '../../core/storage/database.dart';
import '../../core/storage/preferences.dart';
import '../../core/storage/providers.dart';
import 'session_transfer.dart';

/// The format Settings › Data names as the default.
core.ExportFormat defaultExportFormat(AppPrefs prefs) =>
    prefs.get(Prefs.exportFormat) == 'csv'
    ? core.ExportFormat.csv
    : core.ExportFormat.zip;

/// Asks which format to export in; the default is pre-selected. `null` when
/// the user dismisses the sheet.
Future<core.ExportFormat?> chooseExportFormat(
  BuildContext context,
  core.ExportFormat preferred,
) {
  final l10n = AppLocalizations.of(context);
  return showModalBottomSheet<core.ExportFormat>(
    context: context,
    showDragHandle: true,
    builder: (context) => SafeArea(
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          for (final f in core.ExportFormat.values)
            ListTile(
              leading: Icon(
                f == core.ExportFormat.zip
                    ? Icons.folder_zip_outlined
                    : Icons.table_chart_outlined,
              ),
              title: Text(
                f == core.ExportFormat.zip ? l10n.exportZip : l10n.exportCsv,
              ),
              subtitle: f == core.ExportFormat.csv
                  ? Text(l10n.exportCsvMetaNote)
                  : null,
              selected: f == preferred,
              onTap: () => Navigator.of(context).pop(f),
            ),
        ],
      ),
    ),
  );
}

/// Builds and saves the export of each session in [sessions]; reports the
/// outcome in a snack bar.
Future<void> exportSessions({
  required BuildContext context,
  required WidgetRef ref,
  required List<Session> sessions,
  required core.ExportFormat format,
}) async {
  final l10n = AppLocalizations.of(context);
  final messenger = ScaffoldMessenger.of(context);
  final transfer = ref.read(sessionTransferProvider);
  final files = ref.read(fileServiceProvider);
  final log = ref.read(diagnosticsLogProvider);
  var saved = 0;
  try {
    for (final s in sessions) {
      final file = await transfer.buildExport(s, format);
      final ok = await files.saveFile(
        fileName: file.fileName,
        bytes: file.bytes,
        mimeType: mimeTypeOf(file.fileName),
      );
      if (!ok) return; // The user cancelled the dialog: stop quietly.
      final metaName = file.metaFileName;
      final metaBytes = file.metaBytes;
      if (metaName != null && metaBytes != null) {
        await files.saveFile(
          fileName: metaName,
          bytes: metaBytes,
          mimeType: mimeTypeOf(metaName),
        );
      }
      saved++;
    }
  } on Object catch (e) {
    log.warning('export', 'Export failed', e);
    messenger
      ..hideCurrentSnackBar()
      ..showSnackBar(SnackBar(content: Text(l10n.exportFailed)));
    return;
  }
  if (saved > 0) {
    messenger
      ..hideCurrentSnackBar()
      ..showSnackBar(SnackBar(content: Text(l10n.exportDone)));
  }
}
