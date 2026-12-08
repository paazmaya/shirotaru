import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:shirotaru_ui/shirotaru_ui.dart';

import '../../core/l10n/generated/app_localizations.dart';
import '../../core/router/routes.dart';
import '../../core/storage/database.dart';
import '../../core/storage/preferences.dart';
import '../../core/storage/providers.dart';
import '../../core/storage/session_repository.dart';
import '../../widgets/autosave_text_field.dart';
import '../../widgets/formatting.dart';
import '../../widgets/screen_scaffold.dart';
import '../charts/charts_screen.dart';
import '../common/common_screens.dart';
import '../replay/replay_view.dart';
import 'export_action.dart';
import 'session_labels.dart';
import 'sessions_providers.dart';
import 'sessions_screen.dart';

/// `/sessions/:id` and its tabs.
class SessionDetailScreen extends ConsumerWidget {
  /// Creates the screen; [tab] is `null` for the overview.
  const SessionDetailScreen({
    super.key,
    required this.sessionId,
    this.tab,
    this.params = const {},
  });

  /// The session's UUID.
  final String sessionId;

  /// `replay`, `chart`, `timing` or `lineage`.
  final String? tab;

  /// Query parameters of the URL.
  final Map<String, String> params;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l10n = AppLocalizations.of(context);
    final session = ref.watch(sessionProvider(sessionId));
    final window = Breakpoints.ofContext(context);
    return session.when(
      loading: () => ScreenScaffold(
        title: l10n.sessionsTitle,
        body: LoadingState(label: l10n.loading),
      ),
      error: (e, _) => ScreenScaffold(
        title: l10n.sessionsTitle,
        body: ErrorState(
          title: l10n.errorGenericTitle,
          message: l10n.errorGenericMessage,
          actionLabel: l10n.actionRetry,
          onAction: () => ref.invalidate(sessionProvider(sessionId)),
        ),
      ),
      data: (row) {
        if (row == null) return const NotOnDeviceScreen();
        final detail = _Detail(session: row, tab: tab);
        final title = row.name.isEmpty ? l10n.sessionUnnamed : row.name;
        return ScreenScaffold(
          title: title,
          actions: [
            IconButton(
              icon: const Icon(Icons.ios_share_outlined),
              tooltip: l10n.actionExport,
              onPressed: () => _export(context, ref, row),
            ),
            IconButton(
              icon: const Icon(Icons.delete_outline),
              tooltip: l10n.actionDelete,
              onPressed: () => _delete(context, ref, row),
            ),
          ],
          body: window.hasPanes
              ? _Wide(sessionId: sessionId, params: params, detail: detail)
              : detail,
        );
      },
    );
  }

  Future<void> _export(BuildContext context, WidgetRef ref, Session row) async {
    final format = await chooseExportFormat(
      context,
      defaultExportFormat(ref.read(prefsProvider)),
    );
    if (format == null || !context.mounted) return;
    await exportSessions(
      context: context,
      ref: ref,
      sessions: [row],
      format: format,
    );
  }

  Future<void> _delete(BuildContext context, WidgetRef ref, Session row) async {
    final l10n = AppLocalizations.of(context);
    final repo = ref.read(sessionRepositoryProvider);
    final router = GoRouter.of(context);
    final messenger = ScaffoldMessenger.of(context);
    await repo.delete(row.id);
    router.go(AppRoutes.sessions);
    messenger
      ..hideCurrentSnackBar()
      ..showSnackBar(
        SnackBar(
          content: Text(l10n.sessionDeleted),
          duration: undoWindow,
          action: SnackBarAction(
            label: l10n.actionUndo,
            onPressed: () => unawaited(repo.undoDelete(row.id)),
          ),
        ),
      );
  }
}

class _Wide extends ConsumerWidget {
  const _Wide({
    required this.sessionId,
    required this.params,
    required this.detail,
  });

  final String sessionId;
  final Map<String, String> params;
  final Widget detail;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final split = ref.watch(prefsProvider).get(Prefs.paneSplit);
    final width = MediaQuery.sizeOf(context).width;
    return Row(
      children: [
        SizedBox(
          width: width * split,
          child: SessionsListPane(params: params, selectedId: sessionId),
        ),
        const VerticalDivider(width: 1),
        Expanded(child: detail),
      ],
    );
  }
}

class _Detail extends StatelessWidget {
  const _Detail({required this.session, required this.tab});

  final Session session;
  final String? tab;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final tabs = <(String?, String)>[
      (null, l10n.tabOverview),
      ('replay', l10n.tabReplay),
      ('chart', l10n.tabChart),
      ('timing', l10n.tabTiming),
      ('lineage', l10n.tabLineage),
    ];
    final index = tabs.indexWhere((t) => t.$1 == tab).clamp(0, tabs.length - 1);
    return Column(
      children: [
        _TabStrip(
          tabs: [for (final t in tabs) t.$2],
          index: index,
          onSelect: (i) {
            final target = tabs[i].$1;
            context.go(
              target == null
                  ? AppRoutes.session(session.id)
                  : AppRoutes.sessionTab(session.id, target),
            );
          },
        ),
        Expanded(
          child: switch (tabs[index].$1) {
            null => _Overview(session: session),
            'replay' => ReplayView(sessionId: session.id),
            'chart' => SessionChartTab(sessionId: session.id),
            final other => PlaceholderBody(
              details: {'session': session.id, 'tab': other},
            ),
          },
        ),
      ],
    );
  }
}

class _TabStrip extends StatelessWidget {
  const _TabStrip({
    required this.tabs,
    required this.index,
    required this.onSelect,
  });

  final List<String> tabs;
  final int index;
  final ValueChanged<int> onSelect;

  @override
  Widget build(BuildContext context) => Align(
    alignment: Alignment.centerLeft,
    child: SingleChildScrollView(
      scrollDirection: Axis.horizontal,
      padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 4),
      child: Row(
        children: [
          for (var i = 0; i < tabs.length; i++)
            Padding(
              padding: const EdgeInsets.only(right: 8),
              child: ChoiceChip(
                label: Text(tabs[i]),
                selected: i == index,
                onSelected: (_) => onSelect(i),
              ),
            ),
        ],
      ),
    ),
  );
}

class _Overview extends ConsumerWidget {
  const _Overview({required this.session});

  final Session session;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l10n = AppLocalizations.of(context);
    final repo = ref.read(sessionRepositoryProvider);
    final tokens = ShirotaruTokens.of(context);
    final accuracy = session.accuracySummary;
    Widget row(String label, Widget value) => Padding(
      padding: const EdgeInsets.symmetric(vertical: 6),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          SizedBox(
            width: 120,
            child: Text(label, style: TextStyle(color: tokens.onSurfaceMuted)),
          ),
          Expanded(child: value),
        ],
      ),
    );
    return ListView(
      padding: const EdgeInsets.all(16),
      children: [
        if (session.approximateReplay) ...[
          AppBanner(icon: Icons.info_outline, message: l10n.detailApproximate),
          const SizedBox(height: 16),
        ],
        // Keyed by id so another session never inherits the typed text.
        AutosaveTextField(
          key: ValueKey('name-${session.id}'),
          initialText: session.name,
          label: l10n.detailName,
          onSave: (v) => unawaited(repo.rename(session.id, v.trim())),
        ),
        const SizedBox(height: 12),
        AutosaveTextField(
          key: ValueKey('notes-${session.id}'),
          initialText: session.notes,
          label: l10n.detailNotes,
          maxLines: null,
          onSave: (v) => unawaited(repo.setNotes(session.id, v)),
        ),
        const SizedBox(height: 16),
        row(
          l10n.detailDate,
          DateText(DateTime.fromMillisecondsSinceEpoch(session.startedAt)),
        ),
        row(
          l10n.detailDuration,
          DurationText(Duration(milliseconds: session.durationMs)),
        ),
        row(
          l10n.detailMode,
          Row(
            children: [
              Icon(modeIcon(session.mode), size: 18),
              const SizedBox(width: 6),
              Text(modeLabel(l10n, session.mode)),
            ],
          ),
        ),
        row(
          l10n.detailAccuracy,
          Text(
            accuracy == null
                ? l10n.detailNoScore
                : l10n.valuePercent(accuracy.round()),
          ),
        ),
        if (session.firmwareVersion.isNotEmpty)
          row(l10n.detailFirmware, Text(session.firmwareVersion)),
        if (session.followsId != null)
          row(
            l10n.modeFollow,
            TextButton(
              onPressed: () =>
                  context.go(AppRoutes.session(session.followsId!)),
              child: Text(session.followsId!),
            ),
          )
        else if (session.referenceUuid != null)
          row(
            l10n.modeFollow,
            AppBanner(
              icon: Icons.link_off,
              message: l10n.detailReferenceMissing,
              actionLabel: l10n.actionImport,
              onAction: () => context.go(AppRoutes.sessionsImport),
            ),
          ),
      ],
    );
  }
}
