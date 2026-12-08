import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:shirotaru_ui/shirotaru_ui.dart';

import '../../core/bridge/rust_bridge.dart';
import '../../core/l10n/generated/app_localizations.dart';
import '../../core/platform.dart';
import '../../core/router/routes.dart';
import '../../widgets/screen_scaffold.dart';

/// Version of the app, kept in step with `pubspec.yaml`.
const appVersion = '0.1.0';

/// Where the source lives.
const sourceUrl = 'https://github.com/paazmaya/shirotaru';

/// `/about`: versions, data location and licences.
class AboutScreen extends ConsumerWidget {
  /// Creates the screen.
  const AboutScreen({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l10n = AppLocalizations.of(context);
    final versions = ref.watch(rustBridgeProvider).versions;
    Widget row(String label, String value) => ListTile(
      enableFeedback: false,
      title: Text(label),
      subtitle: Text(value),
    );
    return ScreenScaffold(
      title: l10n.aboutTitle,
      readingWidth: true,
      body: ListView(
        children: [
          row(l10n.aboutAppVersion, appVersion),
          row(
            l10n.aboutCoreVersion,
            versions?.core ?? l10n.aboutCoreUnavailable,
          ),
          row(
            l10n.aboutProtocol,
            versions == null
                ? l10n.aboutCoreUnavailable
                : '${versions.protoMajor}.${versions.protoMinor}',
          ),
          row(
            l10n.appTitle,
            ref.watch(isWebProvider)
                ? l10n.aboutStorageBrowser
                : l10n.aboutStorageDevice,
          ),
          row(l10n.aboutSource, sourceUrl),
          NavSettingTile(
            icon: Icons.description_outlined,
            title: l10n.aboutLicenses,
            onTap: () => context.go(AppRoutes.licenses),
          ),
        ],
      ),
    );
  }
}

/// `/about/licenses`: the licences of every package the app uses.
class LicensesScreen extends StatelessWidget {
  /// Creates the screen.
  const LicensesScreen({super.key});

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    return ScreenScaffold(
      title: l10n.aboutLicenses,
      body: LicensePage(
        applicationName: l10n.appTitle,
        applicationVersion: appVersion,
      ),
    );
  }
}

/// `/help` and `/help/:topic`: the glossary of the dojo terms the app uses.
class HelpScreen extends StatelessWidget {
  /// Creates the screen; [topic] scrolls to one entry.
  const HelpScreen({super.key, this.topic});

  /// One of the glossary ids, or `null`.
  final String? topic;

  static const _ids = [
    'shomen',
    'floor-zero',
    'session-zero',
    'heading-hold',
    'mag-cal',
    'red-blue',
    'accuracy',
  ];

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final entries = <(String, String, String)>[
      ('shomen', l10n.helpShomen, l10n.helpShomenBody),
      ('floor-zero', l10n.helpFloorZero, l10n.helpFloorZeroBody),
      ('session-zero', l10n.helpSessionZero, l10n.helpSessionZeroBody),
      ('heading-hold', l10n.helpHeadingHold, l10n.helpHeadingHoldBody),
      ('mag-cal', l10n.helpMagCal, l10n.helpMagCalBody),
      ('red-blue', l10n.helpRedBlue, l10n.helpRedBlueBody),
      ('accuracy', l10n.helpAccuracy, l10n.helpAccuracyBody),
    ];
    final tokens = ShirotaruTokens.of(context);
    return ScreenScaffold(
      title: l10n.helpTitle,
      readingWidth: true,
      body: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          for (final (id, title, body) in entries)
            Padding(
              key: ValueKey('help-$id'),
              padding: const EdgeInsets.only(bottom: 16),
              child: Card(
                color: id == topic ? tokens.divider : null,
                child: Padding(
                  padding: const EdgeInsets.all(16),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        title,
                        style: Theme.of(context).textTheme.titleMedium,
                      ),
                      const SizedBox(height: 4),
                      Text(body),
                    ],
                  ),
                ),
              ),
            ),
        ],
      ),
    );
  }

  /// The glossary ids, for the router and tests.
  static List<String> get topics => _ids;
}
