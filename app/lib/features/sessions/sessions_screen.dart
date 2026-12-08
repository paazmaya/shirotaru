import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:intl/intl.dart';
import 'package:shirotaru_ui/shirotaru_ui.dart';

import '../../core/l10n/generated/app_localizations.dart';
import '../../core/platform.dart';
import '../../core/router/routes.dart';
import '../../core/router/session_list_state.dart';
import '../../core/storage/database.dart';
import '../../core/storage/preferences.dart';
import '../../core/storage/providers.dart';
import '../../widgets/filter_bar.dart';
import '../../widgets/screen_scaffold.dart';
import '../../widgets/session_tile.dart';
import '../../widgets/undo_snackbar.dart';
import 'export_action.dart';
import 'sessions_providers.dart';

/// The most sessions the chart workspace overlays (plan.md §15.7.5).
const maxOverlaySessions = 4;

/// `/sessions`: every recording and import, filtered by the URL.
class SessionsScreen extends ConsumerWidget {
  /// Creates the screen.
  const SessionsScreen({super.key, required this.params});

  /// Query parameters of the URL.
  final Map<String, String> params;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l10n = AppLocalizations.of(context);
    final window = Breakpoints.ofContext(context);
    final list = SessionsListPane(params: params, selectedId: null);
    return ScreenScaffold(
      title: l10n.sessionsTitle,
      actions: [
        IconButton(
          icon: const Icon(Icons.file_upload_outlined),
          tooltip: l10n.actionImport,
          onPressed: () => context.go(AppRoutes.sessionsImport),
        ),
      ],
      body: window.hasPanes
          ? _ListDetail(list: list, detail: const _NothingSelected())
          : list,
    );
  }
}

/// List on the left, the selected detail on the right (expanded layouts).
class _ListDetail extends ConsumerWidget {
  const _ListDetail({required this.list, required this.detail});

  final Widget list;
  final Widget detail;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final split = ref.watch(prefsProvider).get(Prefs.paneSplit);
    final width = MediaQuery.sizeOf(context).width;
    return Row(
      children: [
        SizedBox(width: width * split, child: list),
        const VerticalDivider(width: 1),
        Expanded(child: detail),
      ],
    );
  }
}

class _NothingSelected extends StatelessWidget {
  const _NothingSelected();

  @override
  Widget build(BuildContext context) =>
      const Center(child: Icon(Icons.touch_app_outlined, size: 48));
}

/// The filter bar and the grouped list. Reused as the left pane next to a
/// session's detail.
class SessionsListPane extends ConsumerStatefulWidget {
  /// Creates the pane.
  const SessionsListPane({
    super.key,
    required this.params,
    required this.selectedId,
  });

  /// Query parameters of the URL.
  final Map<String, String> params;

  /// The session shown beside the list, if any.
  final String? selectedId;

  @override
  ConsumerState<SessionsListPane> createState() => _SessionsListPaneState();
}

class _SessionsListPaneState extends ConsumerState<SessionsListPane> {
  final Set<String> _selected = {};
  late final ScrollController _scroll;

  @override
  void initState() {
    super.initState();
    _scroll = ScrollController(
      initialScrollOffset: ref.read(sessionsScrollOffsetProvider),
    )..addListener(_rememberOffset);
  }

  void _rememberOffset() {
    if (_scroll.hasClients) {
      ref.read(sessionsScrollOffsetProvider.notifier).remember(_scroll.offset);
    }
  }

  @override
  void dispose() {
    _scroll
      ..removeListener(_rememberOffset)
      ..dispose();
    super.dispose();
  }

  void _apply(SessionListState next) {
    ref
        .read(prefsProvider.notifier)
        .setValue(Prefs.sessionFilters, next.toParams());
    final uri = Uri(
      path: widget.selectedId == null
          ? AppRoutes.sessions
          : AppRoutes.session(widget.selectedId!),
      queryParameters: next.toParams().isEmpty ? null : next.toParams(),
    );
    context.go(uri.toString());
  }

  void _toggle(String id) => setState(() {
    if (!_selected.remove(id)) _selected.add(id);
  });

  Future<void> _exportSelected() async {
    final repo = ref.read(sessionRepositoryProvider);
    final prefs = ref.read(prefsProvider);
    final sessions = <Session>[for (final id in _selected) ?await repo.get(id)];
    if (!mounted) return;
    final format = await chooseExportFormat(
      context,
      defaultExportFormat(prefs),
    );
    if (format == null || !mounted) return;
    await exportSessions(
      context: context,
      ref: ref,
      sessions: sessions,
      format: format,
    );
  }

  Future<void> _deleteSelected() async {
    final l10n = AppLocalizations.of(context);
    final repo = ref.read(sessionRepositoryProvider);
    final ids = _selected.toList();
    setState(_selected.clear);
    for (final id in ids) {
      await repo.delete(id);
    }
    if (!mounted) return;
    showUndoSnackBar(
      context,
      message: l10n.sessionDeleted,
      onUndo: () {
        for (final id in ids) {
          unawaited(repo.undoDelete(id));
        }
      },
    );
  }

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final prefs = ref.watch(prefsProvider);
    final state = effectiveListState(widget.params, prefs);
    final sessions = ref.watch(sessionsProvider(state));
    final selecting = _selected.isNotEmpty;
    return Column(
      children: [
        if (selecting)
          _SelectionBar(
            count: _selected.length,
            onCancel: () => setState(_selected.clear),
            onCompare: _selected.length <= maxOverlaySessions
                ? () => context.go(
                    Uri(
                      path: AppRoutes.charts,
                      queryParameters: {'s': _selected.join(',')},
                    ).toString(),
                  )
                : null,
            onDelete: _deleteSelected,
            onExport: _exportSelected,
          )
        else
          FilterBar(state: state, onChanged: _apply),
        Expanded(
          child: sessions.when(
            loading: () => LoadingState(label: l10n.loading),
            error: (e, _) => ErrorState(
              title: l10n.errorGenericTitle,
              message: l10n.errorGenericMessage,
              actionLabel: l10n.actionRetry,
              onAction: () => ref.invalidate(sessionsProvider(state)),
            ),
            data: (rows) => rows.isEmpty
                ? _Empty(
                    filtered: state.isFiltered,
                    onClear: () {
                      _apply(const SessionListState());
                    },
                  )
                : _GroupedList(
                    rows: rows,
                    group: state.group,
                    controller: _scroll,
                    selectedId: widget.selectedId,
                    selection: _selected,
                    onOpen: (s) {
                      if (selecting) {
                        _toggle(s.id);
                      } else {
                        context.go(
                          Uri(
                            path: AppRoutes.session(s.id),
                            queryParameters: state.toParams().isEmpty
                                ? null
                                : state.toParams(),
                          ).toString(),
                        );
                      }
                    },
                    onSelect: (s) => _toggle(s.id),
                  ),
          ),
        ),
      ],
    );
  }
}

class _SelectionBar extends StatelessWidget {
  const _SelectionBar({
    required this.count,
    required this.onCancel,
    required this.onCompare,
    required this.onDelete,
    required this.onExport,
  });

  final VoidCallback onExport;
  final int count;
  final VoidCallback onCancel;
  final VoidCallback? onCompare;
  final VoidCallback onDelete;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    return Material(
      color: ShirotaruTokens.of(context).surfaceRaised,
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: 8),
        child: Row(
          children: [
            IconButton(
              icon: const Icon(Icons.close),
              tooltip: l10n.actionCancel,
              onPressed: onCancel,
            ),
            Expanded(child: Text(l10n.sessionsSelected(count))),
            IconButton(
              icon: const Icon(Icons.ios_share_outlined),
              tooltip: l10n.actionExport,
              onPressed: onExport,
            ),
            IconButton(
              icon: const Icon(Icons.show_chart),
              tooltip: l10n.actionCompare,
              onPressed: onCompare,
            ),
            IconButton(
              icon: const Icon(Icons.delete_outline),
              tooltip: l10n.actionDelete,
              onPressed: onDelete,
            ),
          ],
        ),
      ),
    );
  }
}

class _Empty extends ConsumerWidget {
  const _Empty({required this.filtered, required this.onClear});

  final bool filtered;
  final VoidCallback onClear;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l10n = AppLocalizations.of(context);
    if (filtered) {
      return EmptyState(
        icon: Icons.filter_alt_off_outlined,
        title: l10n.sessionsEmptyFilteredTitle,
        message: l10n.sessionsEmptyFilteredMessage,
        actionLabel: l10n.sessionsClearFilters,
        onAction: onClear,
      );
    }
    if (ref.watch(isWebProvider)) {
      return EmptyState(
        icon: Icons.file_upload_outlined,
        title: l10n.sessionsEmptyWebTitle,
        message: l10n.sessionsEmptyWebMessage,
        actionLabel: l10n.actionImport,
        onAction: () => context.go(AppRoutes.sessionsImport),
      );
    }
    return EmptyState(
      icon: Icons.sensors_outlined,
      title: l10n.sessionsEmptyMobileTitle,
      message: l10n.sessionsEmptyMobileMessage,
      actionLabel: l10n.sessionsEmptyMobileAction,
      onAction: () => context.go(AppRoutes.live),
    );
  }
}

/// A heading and its rows.
@visibleForTesting
class SessionBucket {
  /// Creates a bucket.
  const SessionBucket(this.heading, this.rows);

  /// Day or week heading; empty for an ungrouped list.
  final String heading;

  /// The rows, in list order.
  final List<Session> rows;
}

/// Groups [rows] (already sorted) under day or week headings without
/// reordering them.
@visibleForTesting
List<SessionBucket> bucketSessions(
  List<Session> rows,
  SessionGroup group,
  String locale,
  String Function(String date) weekLabel,
) {
  if (group == SessionGroup.none) return [SessionBucket('', rows)];
  final day = DateFormat.yMMMEd(locale);
  final short = DateFormat.yMMMd(locale);
  final out = <SessionBucket>[];
  String? currentKey;
  for (final s in rows) {
    final t = DateTime.fromMillisecondsSinceEpoch(s.startedAt);
    final (key, heading) = switch (group) {
      SessionGroup.week => () {
        final monday = DateTime(t.year, t.month, t.day - (t.weekday - 1));
        return (
          '${monday.year}-${monday.month}-${monday.day}',
          weekLabel(short.format(monday)),
        );
      }(),
      _ => ('${t.year}-${t.month}-${t.day}', day.format(t)),
    };
    if (key != currentKey) {
      currentKey = key;
      out.add(SessionBucket(heading, []));
    }
    out.last.rows.add(s);
  }
  return out;
}

class _GroupedList extends StatelessWidget {
  const _GroupedList({
    required this.rows,
    required this.group,
    required this.controller,
    required this.selectedId,
    required this.selection,
    required this.onOpen,
    required this.onSelect,
  });

  final List<Session> rows;
  final SessionGroup group;
  final ScrollController controller;
  final String? selectedId;
  final Set<String> selection;
  final ValueChanged<Session> onOpen;
  final ValueChanged<Session> onSelect;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final locale = Localizations.localeOf(context).toString();
    final buckets = bucketSessions(rows, group, locale, l10n.weekOf);
    final items = <Object>[
      for (final b in buckets) ...[
        if (b.heading.isNotEmpty) b.heading,
        ...b.rows,
      ],
    ];
    return ListView.builder(
      controller: controller,
      itemCount: items.length,
      itemBuilder: (context, i) {
        final item = items[i];
        if (item is String) {
          return Semantics(
            header: true,
            child: Padding(
              padding: const EdgeInsets.fromLTRB(16, 16, 16, 4),
              child: Text(item, style: Theme.of(context).textTheme.titleSmall),
            ),
          );
        }
        final s = item as Session;
        return SessionTile(
          session: s,
          selected: selection.contains(s.id) || s.id == selectedId,
          selecting: selection.isNotEmpty,
          onTap: () => onOpen(s),
          onLongPress: () => onSelect(s),
        );
      },
    );
  }
}
