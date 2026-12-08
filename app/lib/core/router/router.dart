import 'dart:async';

import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';

import '../../features/about/about_screens.dart';
import '../../features/charts/charts_screen.dart';
import '../../features/common/common_screens.dart';
import '../../features/onboarding/welcome_screen.dart';
import '../../features/sessions/import_screen.dart';
import '../../features/sessions/session_detail_screen.dart';
import '../../features/sessions/sessions_screen.dart';
import '../../features/settings/settings_screen.dart';
import '../../widgets/adaptive_scaffold.dart';
import '../../widgets/destinations.dart';
import '../l10n/generated/app_localizations.dart';
import '../storage/preferences.dart';
import '../platform.dart';
import '../storage/providers.dart';
import 'routes.dart';

/// Where `/` goes (plan.md §15.3): the route the user left, else the first-run
/// flow, else Live on a phone and Sessions in the browser.
String homeLocation(AppPrefs prefs, {required bool web}) {
  final last = prefs.get(Prefs.lastRoute);
  if (last.isNotEmpty) {
    final uri = Uri.tryParse(last);
    if (uri != null &&
        uri.path != AppRoutes.root &&
        !(web && AppRoutes.isMobileOnly(uri.path))) {
      return last;
    }
  }
  if (!prefs.get(Prefs.welcomeDone)) return AppRoutes.welcome;
  return web ? AppRoutes.sessions : AppRoutes.live;
}

/// A screen that only exists with the stick; the browser shows why not.
Widget _mobileOnly(bool web, Widget Function() build) =>
    web ? const NotOnWebScreen() : build();

/// Builds the router. [web] is a parameter so tests can check both layouts.
GoRouter buildRouter({
  required AppPrefs Function() prefs,
  required void Function(String location) onLocation,
  bool? web,
  String initialLocation = AppRoutes.root,
}) {
  final isWeb = web ?? kIsWeb;
  final router = GoRouter(
    initialLocation: initialLocation,
    redirect: (context, state) {
      if (state.uri.path == AppRoutes.root) {
        return homeLocation(prefs(), web: isWeb);
      }
      return null;
    },
    errorBuilder: (context, state) => const NotFoundScreen(),
    routes: [
      GoRoute(
        path: AppRoutes.welcome,
        builder: (context, state) => WelcomeScreen(
          step:
              ((int.tryParse(state.uri.queryParameters['step'] ?? '') ?? 1) - 1)
                  .clamp(0, 99),
          web: isWeb,
        ),
      ),
      StatefulShellRoute.indexedStack(
        builder: (context, state, shell) => _Shell(shell: shell, web: isWeb),
        branches: [
          // Live
          StatefulShellBranch(
            routes: [
              GoRoute(
                path: AppRoutes.live,
                builder: (context, state) => _mobileOnly(
                  isWeb,
                  () => PlaceholderScreen(
                    title: AppLocalizations.of(context).liveTitle,
                    details: state.uri.queryParameters,
                  ),
                ),
              ),
              GoRoute(
                path: AppRoutes.drills,
                builder: (context, state) => _mobileOnly(
                  isWeb,
                  () => PlaceholderScreen(
                    title: AppLocalizations.of(context).drillsTitle,
                  ),
                ),
                routes: [
                  GoRoute(
                    path: ':presetId',
                    builder: (context, state) => _mobileOnly(
                      isWeb,
                      () => PlaceholderScreen(
                        title: AppLocalizations.of(context).drillsTitle,
                        details: {'preset': state.pathParameters['presetId']!},
                      ),
                    ),
                  ),
                ],
              ),
            ],
          ),
          // Sessions
          StatefulShellBranch(
            routes: [
              GoRoute(
                path: AppRoutes.sessions,
                builder: (context, state) =>
                    SessionsScreen(params: state.uri.queryParameters),
                routes: [
                  GoRoute(
                    path: 'import',
                    builder: (context, state) => const ImportScreen(),
                  ),
                  GoRoute(
                    path: ':sessionId',
                    builder: (context, state) => SessionDetailScreen(
                      sessionId: state.pathParameters['sessionId']!,
                      params: state.uri.queryParameters,
                    ),
                    routes: [
                      for (final tab in sessionTabs)
                        GoRoute(
                          path: tab,
                          builder: (context, state) => SessionDetailScreen(
                            sessionId: state.pathParameters['sessionId']!,
                            tab: tab,
                            params: state.uri.queryParameters,
                          ),
                        ),
                    ],
                  ),
                ],
              ),
            ],
          ),
          // Charts
          StatefulShellBranch(
            routes: [
              GoRoute(
                path: AppRoutes.charts,
                builder: (context, state) =>
                    ChartsScreen(params: state.uri.queryParameters),
                routes: [
                  GoRoute(
                    path: 'presets/:presetId',
                    builder: (context, state) => ChartPresetScreen(
                      presetId: state.pathParameters['presetId']!,
                      params: state.uri.queryParameters,
                    ),
                  ),
                ],
              ),
            ],
          ),
          // Stick
          StatefulShellBranch(
            routes: [
              GoRoute(
                path: AppRoutes.stick,
                builder: (context, state) => _mobileOnly(
                  isWeb,
                  () => PlaceholderScreen(
                    title: AppLocalizations.of(context).stickTitle,
                  ),
                ),
                routes: [
                  for (final (path, title)
                      in <(String, String Function(AppLocalizations))>[
                        ('zero', (l) => l.zeroTitle),
                        ('floor-zero', (l) => l.floorZeroTitle),
                        ('mag-cal', (l) => l.magCalTitle),
                        ('diagnostics', (l) => l.diagnosticsTitle),
                      ])
                    GoRoute(
                      path: path,
                      builder: (context, state) => _mobileOnly(
                        isWeb,
                        () => PlaceholderScreen(
                          title: title(AppLocalizations.of(context)),
                          details: state.uri.queryParameters,
                        ),
                      ),
                    ),
                ],
              ),
            ],
          ),
          // Settings, with About and Help linked from it
          StatefulShellBranch(
            routes: [
              GoRoute(
                path: AppRoutes.settings,
                builder: (context, state) =>
                    SettingsScreen(query: state.uri.queryParameters['q'] ?? ''),
                routes: [
                  GoRoute(
                    path: ':section',
                    builder: (context, state) => SettingsScreen(
                      section: state.pathParameters['section'],
                      query: state.uri.queryParameters['q'] ?? '',
                    ),
                  ),
                ],
              ),
              GoRoute(
                path: AppRoutes.about,
                builder: (context, state) => const AboutScreen(),
                routes: [
                  GoRoute(
                    path: 'licenses',
                    builder: (context, state) => const LicensesScreen(),
                  ),
                ],
              ),
              GoRoute(
                path: AppRoutes.help,
                builder: (context, state) => const HelpScreen(),
                routes: [
                  GoRoute(
                    path: ':topic',
                    builder: (context, state) =>
                        HelpScreen(topic: state.pathParameters['topic']),
                  ),
                ],
              ),
            ],
          ),
        ],
      ),
    ],
  );
  void remember() {
    final config = router.routerDelegate.currentConfiguration;
    if (config.isError) return;
    final uri = config.uri;
    if (uri.path == AppRoutes.root) return;
    onLocation(uri.toString());
  }

  router.routerDelegate.addListener(remember);
  return router;
}

/// The router of the running app: every change of location is remembered so a
/// restart reopens the last route (plan.md §15.4).
final routerProvider = Provider<GoRouter>((ref) {
  final router = buildRouter(
    prefs: () => ref.read(prefsProvider),
    // The router notifies while the tree may be building; a provider must not
    // change then, so the write waits for the end of the current turn.
    onLocation: (location) => scheduleMicrotask(() {
      if (ref.mounted) {
        ref.read(prefsProvider.notifier).setValue(Prefs.lastRoute, location);
      }
    }),
    web: ref.watch(isWebProvider),
  );
  ref.onDispose(router.dispose);
  return router;
});

class _Shell extends ConsumerWidget {
  const _Shell({required this.shell, required this.web});

  final StatefulNavigationShell shell;
  final bool web;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final destinations = AppDestination.visible(web: web);
    final current = AppDestination.values[shell.currentIndex];
    return AdaptiveScaffold(
      destinations: destinations,
      selected: destinations.contains(current) ? current : null,
      onSelect: (d) {
        final index = AppDestination.values.indexOf(d);
        shell.goBranch(index, initialLocation: index == shell.currentIndex);
      },
      body: shell,
    );
  }
}
