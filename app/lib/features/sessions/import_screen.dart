import 'dart:async';

import 'package:desktop_drop/desktop_drop.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:shirotaru_ui/shirotaru_ui.dart';

import '../../core/files/file_service.dart';
import '../../core/l10n/generated/app_localizations.dart';
import '../../core/router/routes.dart';
import '../../widgets/screen_scaffold.dart';
import 'session_transfer.dart';

/// `/sessions/import`: choose or drop CSV and ZIP files (plan.md §15.7.2).
class ImportScreen extends ConsumerStatefulWidget {
  /// Creates the screen.
  const ImportScreen({super.key});

  @override
  ConsumerState<ImportScreen> createState() => _ImportScreenState();
}

class _ImportScreenState extends ConsumerState<ImportScreen> {
  List<ImportResult> _results = const [];
  bool _busy = false;
  bool _dragging = false;

  Future<void> _choose() async {
    final picked = await ref.read(fileServiceProvider).pickImportFiles();
    await _import(picked);
  }

  Future<void> _import(List<PickedFile> picked) async {
    if (picked.isEmpty || _busy) return;
    setState(() => _busy = true);
    try {
      final results = await ref
          .read(sessionTransferProvider)
          .importFiles(picked);
      if (!mounted) return;
      setState(() => _results = results);
      // A single new session is the thing the user came for: open it.
      final added = results.where((r) => r.status == ImportStatus.added);
      if (results.length == 1 && added.length == 1) {
        context.go(AppRoutes.session(added.single.sessionId!));
      }
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  Future<void> _dropped(DropDoneDetails detail) async {
    final picked = <PickedFile>[];
    for (final f in detail.files) {
      picked.add(PickedFile(f.name, await f.readAsBytes()));
    }
    await _import(picked);
  }

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final tokens = ShirotaruTokens.of(context);
    final theme = Theme.of(context);
    return ScreenScaffold(
      title: l10n.importTitle,
      readingWidth: true,
      body: DropTarget(
        onDragEntered: (_) => setState(() => _dragging = true),
        onDragExited: (_) => setState(() => _dragging = false),
        onDragDone: (detail) {
          setState(() => _dragging = false);
          unawaited(_dropped(detail));
        },
        child: ListView(
          padding: const EdgeInsets.all(16),
          children: [
            Text(l10n.importIntro, style: theme.textTheme.bodyLarge),
            const SizedBox(height: 16),
            Semantics(
              container: true,
              label: l10n.importDrop,
              child: Container(
                key: const ValueKey('drop-zone'),
                padding: const EdgeInsets.symmetric(
                  vertical: 32,
                  horizontal: 16,
                ),
                decoration: BoxDecoration(
                  color: _dragging
                      ? tokens.accent.withValues(alpha: 0.12)
                      : tokens.surfaceRaised,
                  border: Border.all(
                    color: _dragging ? tokens.accent : tokens.divider,
                    width: _dragging ? 2 : 1,
                  ),
                  borderRadius: BorderRadius.circular(12),
                ),
                child: Column(
                  children: [
                    Icon(
                      Icons.upload_file_outlined,
                      size: 40,
                      color: tokens.onSurfaceMuted,
                    ),
                    const SizedBox(height: 8),
                    Text(l10n.importDrop, style: theme.textTheme.titleMedium),
                    const SizedBox(height: 16),
                    FilledButton.icon(
                      icon: const Icon(Icons.folder_open_outlined),
                      label: Text(
                        _results.isEmpty ? l10n.importChoose : l10n.importMore,
                      ),
                      onPressed: _busy ? null : _choose,
                    ),
                  ],
                ),
              ),
            ),
            if (_busy) ...[
              const SizedBox(height: 16),
              LoadingState(label: l10n.importWorking),
            ],
            for (final r in _results) _ResultTile(result: r),
          ],
        ),
      ),
    );
  }
}

class _ResultTile extends StatelessWidget {
  const _ResultTile({required this.result});

  final ImportResult result;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final tokens = ShirotaruTokens.of(context);
    final (icon, label) = switch (result.status) {
      ImportStatus.added => (Icons.check_circle_outline, l10n.importAdded),
      ImportStatus.alreadyHere => (Icons.info_outline, l10n.importAlready),
      ImportStatus.failed => (Icons.error_outline, l10n.importFailed),
    };
    final detail = <String>[
      if (result.status == ImportStatus.failed && result.error != null)
        result.errorLine == null
            ? result.error!
            : l10n.importFailedLine(result.errorLine!, result.error!),
      if (result.status != ImportStatus.failed && result.approximate)
        l10n.importApproximate,
      if (result.status != ImportStatus.failed && result.schemaV1)
        l10n.importV1,
    ];
    return Padding(
      padding: const EdgeInsets.only(top: 12),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Icon(icon, color: tokens.onSurface),
          const SizedBox(width: 12),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  '$label: ${result.fileName}',
                  style: Theme.of(context).textTheme.titleSmall,
                ),
                for (final d in detail)
                  Text(d, style: TextStyle(color: tokens.onSurfaceMuted)),
              ],
            ),
          ),
          if (result.sessionId != null)
            TextButton(
              onPressed: () => context.go(AppRoutes.session(result.sessionId!)),
              child: Text(l10n.importOpen),
            ),
        ],
      ),
    );
  }
}
