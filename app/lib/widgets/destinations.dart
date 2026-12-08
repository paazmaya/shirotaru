import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';

import '../core/l10n/generated/app_localizations.dart';
import '../core/router/routes.dart';

/// The five top-level destinations (plan.md §15.2).
enum AppDestination {
  /// Live view; mobile only.
  live(
    AppRoutes.live,
    Icons.sensors_outlined,
    Icons.sensors,
    webVisible: false,
  ),

  /// Session list and detail.
  sessions(
    AppRoutes.sessions,
    Icons.history_outlined,
    Icons.history,
    webVisible: true,
  ),

  /// Chart workspace.
  charts(
    AppRoutes.charts,
    Icons.show_chart_outlined,
    Icons.show_chart,
    webVisible: true,
  ),

  /// Stick panel; mobile only.
  stick(
    AppRoutes.stick,
    Icons.straighten_outlined,
    Icons.straighten,
    webVisible: false,
  ),

  /// Settings.
  settings(
    AppRoutes.settings,
    Icons.settings_outlined,
    Icons.settings,
    webVisible: true,
  );

  const AppDestination(
    this.path,
    this.icon,
    this.selectedIcon, {
    required this.webVisible,
  });

  /// The path the destination opens.
  final String path;

  /// Icon.
  final IconData icon;

  /// Icon when selected.
  final IconData selectedIcon;

  /// Shown in the browser build.
  final bool webVisible;

  /// The localised name.
  String label(AppLocalizations l10n) => switch (this) {
    live => l10n.navLive,
    sessions => l10n.navSessions,
    charts => l10n.navCharts,
    stick => l10n.navStick,
    settings => l10n.navSettings,
  };

  /// The destinations to show; the browser has three.
  static List<AppDestination> visible({bool? web}) => [
    for (final d in values)
      if (!(web ?? kIsWeb) || d.webVisible) d,
  ];
}
