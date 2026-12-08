import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:shirotaru_ui/shirotaru_ui.dart';

import '../core/connection/connection_status.dart';
import '../core/l10n/generated/app_localizations.dart';
import '../core/router/routes.dart';
import 'destinations.dart';
import 'recording_bar.dart';

/// Bottom bar, rail or labelled rail by width, hosting the pinned recording
/// bar (plan.md §15.5). Layout follows the available width, never the platform.
class AdaptiveScaffold extends ConsumerWidget {
  /// Creates the scaffold.
  const AdaptiveScaffold({
    super.key,
    required this.destinations,
    required this.selected,
    required this.onSelect,
    required this.body,
    this.onStopRecording,
  });

  /// The destinations to offer.
  final List<AppDestination> destinations;

  /// The destination shown, or `null` when none matches (a secondary panel).
  final AppDestination? selected;

  /// Called with the destination the user picked.
  final ValueChanged<AppDestination> onSelect;

  /// The current screen.
  final Widget body;

  /// Asked to stop the recording; slice 3 supplies the confirmation sheet.
  final VoidCallback? onStopRecording;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l10n = AppLocalizations.of(context);
    final width = MediaQuery.sizeOf(context).width;
    final window = Breakpoints.of(width);
    final recording = ref.watch(recordingStatusProvider);
    final index = selected == null ? null : destinations.indexOf(selected!);

    final bar = recording == null
        ? null
        : RecordingBar(
            elapsed: recording.elapsed,
            onOpen: () => context.go(AppRoutes.live),
            onStop: onStopRecording ?? () => context.go(AppRoutes.live),
          );

    Widget content = Column(
      children: [
        ?bar,
        Expanded(child: body),
      ],
    );

    if (!window.usesRail) {
      return Scaffold(
        body: content,
        bottomNavigationBar: NavigationBar(
          selectedIndex: index ?? 0,
          onDestinationSelected: (i) => onSelect(destinations[i]),
          // No destination highlighted on a secondary panel is not possible
          // with a NavigationBar; the first one stays marked.
          destinations: [
            for (final d in destinations)
              NavigationDestination(
                icon: Icon(d.icon),
                selectedIcon: Icon(d.selectedIcon),
                label: d.label(l10n),
                tooltip: d.label(l10n),
              ),
          ],
        ),
      );
    }

    content = Row(
      children: [
        NavigationRail(
          selectedIndex: index,
          extended: false,
          labelType: window.labelledRail
              ? NavigationRailLabelType.all
              : NavigationRailLabelType.selected,
          onDestinationSelected: (i) => onSelect(destinations[i]),
          destinations: [
            for (final d in destinations)
              NavigationRailDestination(
                icon: Icon(d.icon),
                selectedIcon: Icon(d.selectedIcon),
                label: Text(d.label(l10n)),
                padding: const EdgeInsets.symmetric(vertical: 4),
              ),
          ],
        ),
        const VerticalDivider(width: 1),
        Expanded(child: content),
      ],
    );
    return Scaffold(body: content);
  }
}
