import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:shirotaru_ui/shirotaru_ui.dart';

import '../../core/l10n/generated/app_localizations.dart';
import '../../core/router/routes.dart';
import '../../core/storage/database.dart';
import '../../core/storage/preferences.dart';
import '../../core/storage/providers.dart';
import '../../widgets/screen_scaffold.dart';
import 'chart_spec.dart';
import 'charts_workspace.dart';

/// The defaults of Settings › Charts, as a spec without sessions.
ChartSpec chartDefaults(AppPrefs prefs) => ChartSpec(
  tips: TipsMode.parse(prefs.get(Prefs.tipsMode)),
  frame: ChartFrame.parse(prefs.get(Prefs.chartFrame)),
);

/// A spec with the starting series when none was chosen yet.
ChartSpec withDefaultSeries(ChartSpec spec) =>
    spec.picks.isEmpty && spec.sessionIds.isNotEmpty
    ? spec.copyWith(picks: [defaultPick])
    : spec;

String _location(ChartSpec spec) =>
    Uri(path: AppRoutes.charts, queryParameters: spec.toParams()).toString();

/// `/charts`: the chart workspace. Its whole state is in the URL.
class ChartsScreen extends ConsumerWidget {
  /// Creates the screen for the URL's [params].
  const ChartsScreen({super.key, this.params = const {}});

  /// Query parameters: `s`, `y`, `x`, `tips`, `frame`, `off`.
  final Map<String, String> params;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l10n = AppLocalizations.of(context);
    final prefs = ref.watch(prefsProvider);
    final defaults = chartDefaults(prefs);
    final spec = withDefaultSeries(
      ChartSpec.fromParams(params, tips: defaults.tips, frame: defaults.frame),
    );
    return ScreenScaffold(
      title: l10n.chartsTitle,
      body: ChartWorkspace(
        spec: spec,
        onChanged: (next) => context.go(_location(next)),
        onPreset: (next, id) => context.go(
          Uri(
            path: AppRoutes.chartPreset(id),
            queryParameters: {
              if (next.sessionIds.isNotEmpty) 's': next.sessionIds.join(','),
            },
          ).toString(),
        ),
      ),
    );
  }
}

/// A saved preset by id.
final chartPresetProvider = FutureProvider.autoDispose
    .family<ChartPreset?, String>(
      (ref, id) => ref.watch(appDatabaseProvider).chartPresetById(id),
    );

/// `/charts/presets/:id`: the workspace with a preset's series and modes. The
/// sessions come from the URL, so a preset works on any session set.
class ChartPresetScreen extends ConsumerWidget {
  /// Creates the screen.
  const ChartPresetScreen({
    super.key,
    required this.presetId,
    this.params = const {},
  });

  /// The preset's UUID.
  final String presetId;

  /// Query parameters (`s` names the sessions).
  final Map<String, String> params;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l10n = AppLocalizations.of(context);
    final preset = ref.watch(chartPresetProvider(presetId));
    return ScreenScaffold(
      title: l10n.chartsTitle,
      body: preset.when(
        loading: () => LoadingState(label: l10n.loading),
        error: (e, _) => ErrorState(
          title: l10n.errorGenericTitle,
          message: l10n.errorGenericMessage,
          actionLabel: l10n.actionRetry,
          onAction: () => ref.invalidate(chartPresetProvider(presetId)),
        ),
        data: (row) {
          if (row == null) {
            return EmptyState(
              icon: Icons.bookmark_border,
              title: l10n.chartsPresetNotFound,
              message: l10n.chartsEmptyMessage,
              actionLabel: l10n.chartsTitle,
              onAction: () => context.go(AppRoutes.charts),
            );
          }
          final ids = (params['s'] ?? '')
              .split(',')
              .where((e) => e.isNotEmpty)
              .take(maxSessions)
              .toList();
          final spec = ChartSpec.fromJson(row.json, sessionIds: ids);
          return ChartWorkspace(
            spec: spec,
            onChanged: (next) => context.go(_location(next)),
            onPreset: (next, id) => context.go(
              Uri(
                path: AppRoutes.chartPreset(id),
                queryParameters: {
                  if (next.sessionIds.isNotEmpty)
                    's': next.sessionIds.join(','),
                },
              ).toString(),
            ),
          );
        },
      ),
    );
  }
}

/// The Chart tab of a session: this session, pre-selected (plan.md §15.7.3).
class SessionChartTab extends ConsumerStatefulWidget {
  /// Creates the tab.
  const SessionChartTab({super.key, required this.sessionId});

  /// The session.
  final String sessionId;

  @override
  ConsumerState<SessionChartTab> createState() => _SessionChartTabState();
}

class _SessionChartTabState extends ConsumerState<SessionChartTab> {
  ChartSpec? _spec;

  @override
  Widget build(BuildContext context) {
    final spec =
        _spec ??
        chartDefaults(ref.read(prefsProvider))
            .copyWith(sessionIds: [widget.sessionId], picks: [defaultPick]);
    return ChartWorkspace(
      spec: spec,
      linkCursor: true,
      fixedSessions: true,
      onChanged: (next) => setState(() => _spec = next),
    );
  }
}
