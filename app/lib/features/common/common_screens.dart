import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import 'package:shirotaru_ui/shirotaru_ui.dart';

import '../../core/l10n/generated/app_localizations.dart';
import '../../core/router/routes.dart';
import '../../widgets/screen_scaffold.dart';

/// A screen whose route, parameters and chrome exist but whose content comes
/// in a later slice. The address already works and is remembered.
class PlaceholderScreen extends StatelessWidget {
  /// Creates the screen.
  const PlaceholderScreen({super.key, required this.title, this.details});

  /// Screen title.
  final String title;

  /// Parameters of the route, shown so the link can be checked.
  final Map<String, String>? details;

  @override
  Widget build(BuildContext context) {
    return ScreenScaffold(
      title: title,
      body: PlaceholderBody(details: details),
    );
  }
}

/// The content of a [PlaceholderScreen], also used inside tabs.
class PlaceholderBody extends StatelessWidget {
  /// Creates the content.
  const PlaceholderBody({super.key, this.details});

  /// Parameters of the route.
  final Map<String, String>? details;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    return Column(
      children: [
        Expanded(
          child: EmptyState(
            icon: Icons.construction_outlined,
            title: l10n.comingNextTitle,
            message: l10n.comingNextMessage,
          ),
        ),
        if (details != null && details!.isNotEmpty)
          Padding(
            padding: const EdgeInsets.all(16),
            child: Text(
              details!.entries.map((e) => '${e.key} = ${e.value}').join('\n'),
              style: const TextStyle(fontFamily: 'monospace'),
            ),
          ),
      ],
    );
  }
}

/// The address leads nowhere.
class NotFoundScreen extends StatelessWidget {
  /// Creates the screen.
  const NotFoundScreen({super.key});

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    return ScreenScaffold(
      title: l10n.notFoundTitle,
      copyLink: false,
      showStatus: false,
      body: EmptyState(
        icon: Icons.explore_off_outlined,
        title: l10n.notFoundTitle,
        message: l10n.notFoundMessage,
        actionLabel: l10n.notFoundAction,
        onAction: () => context.go(AppRoutes.root),
      ),
    );
  }
}

/// A session link that does not resolve here (plan.md §15.3). Later the same
/// screen can offer to load it from the cloud.
class NotOnDeviceScreen extends StatelessWidget {
  /// Creates the screen.
  const NotOnDeviceScreen({super.key});

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    return ScreenScaffold(
      title: l10n.notOnDeviceTitle,
      body: EmptyState(
        icon: Icons.cloud_off_outlined,
        title: l10n.notOnDeviceTitle,
        message: l10n.notOnDeviceMessage,
        actionLabel: l10n.actionImport,
        onAction: () => context.go(AppRoutes.sessionsImport),
      ),
    );
  }
}

/// A route that needs the stick, opened in the browser.
class NotOnWebScreen extends StatelessWidget {
  /// Creates the screen.
  const NotOnWebScreen({super.key});

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    return ScreenScaffold(
      title: l10n.notOnWebTitle,
      showStatus: false,
      body: EmptyState(
        icon: Icons.phone_android_outlined,
        title: l10n.notOnWebTitle,
        message: l10n.notOnWebMessage,
        actionLabel: l10n.navSessions,
        onAction: () => context.go(AppRoutes.sessions),
      ),
    );
  }
}
