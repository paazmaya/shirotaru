import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';

import '../../core/l10n/generated/app_localizations.dart';
import '../../core/router/routes.dart';
import '../../core/storage/preferences.dart';
import '../../core/storage/providers.dart';
import '../../widgets/screen_scaffold.dart';
import '../../widgets/step_flow.dart';

/// `/welcome`: what the app does, why it asks for permissions (shown before
/// the system prompt), connecting and floor-zero. It can be skipped and
/// resumed through `step`. In the browser it explains the viewer instead.
class WelcomeScreen extends ConsumerWidget {
  /// Creates the screen; [step] is zero-based.
  const WelcomeScreen({super.key, this.step = 0, this.web});

  /// The step to show.
  final int step;

  /// Overrides the platform check, for tests.
  final bool? web;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l10n = AppLocalizations.of(context);
    final isWeb = web ?? kIsWeb;
    final steps = isWeb
        ? [
            FlowStep(
              icon: Icons.file_upload_outlined,
              title: l10n.welcomeWebTitle,
              body: l10n.welcomeWebBody,
            ),
          ]
        : [
            FlowStep(
              icon: Icons.sports_martial_arts_outlined,
              title: l10n.welcomeWhatTitle,
              body: l10n.welcomeWhatBody,
            ),
            FlowStep(
              icon: Icons.bluetooth,
              title: l10n.welcomePermTitle,
              body: l10n.welcomePermBody,
            ),
            FlowStep(
              icon: Icons.sensors,
              title: l10n.welcomeConnectTitle,
              body: l10n.welcomeConnectBody,
            ),
            FlowStep(
              icon: Icons.straighten,
              title: l10n.welcomeFloorTitle,
              body: l10n.welcomeFloorBody,
            ),
            FlowStep(
              icon: Icons.check_circle_outline,
              title: l10n.welcomeDoneTitle,
              body: l10n.welcomeDoneBody,
            ),
          ];

    void leave(String destination) {
      ref.read(prefsProvider.notifier).setValue(Prefs.welcomeDone, true);
      context.go(destination);
    }

    final home = isWeb ? AppRoutes.sessions : AppRoutes.live;
    return ScreenScaffold(
      title: l10n.welcomeTitle,
      showStatus: false,
      readingWidth: true,
      body: StepFlow(
        steps: steps,
        index: step,
        onStep: (i) => context.go('${AppRoutes.welcome}?step=${i + 1}'),
        onSkip: () => leave(home),
        onFinish: () => leave(isWeb ? AppRoutes.sessionsImport : home),
        finishLabel: isWeb ? l10n.actionImport : null,
      ),
    );
  }
}
