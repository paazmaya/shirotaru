import 'package:flutter/material.dart';
import 'package:shirotaru_ui/shirotaru_ui.dart';

import '../core/l10n/generated/app_localizations.dart';

/// One step of a [StepFlow].
class FlowStep {
  /// Creates a step.
  const FlowStep({required this.title, required this.body, this.icon});

  /// Heading.
  final String title;

  /// Explanation.
  final String body;

  /// Illustration.
  final IconData? icon;
}

/// Step indicator with Back and Next, resumable through the `step` parameter
/// of the URL (plan.md §15.6).
class StepFlow extends StatelessWidget {
  /// Creates the flow.
  const StepFlow({
    super.key,
    required this.steps,
    required this.index,
    required this.onStep,
    required this.onFinish,
    this.onSkip,
    this.finishLabel,
  });

  /// The steps.
  final List<FlowStep> steps;

  /// The current step, zero-based.
  final int index;

  /// Moves to a step.
  final ValueChanged<int> onStep;

  /// Called by the last step's button.
  final VoidCallback onFinish;

  /// Leaves the flow early; `null` hides Skip.
  final VoidCallback? onSkip;

  /// Label of the last button; defaults to Done.
  final String? finishLabel;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final tokens = ShirotaruTokens.of(context);
    final i = index.clamp(0, steps.length - 1);
    final step = steps[i];
    final last = i == steps.length - 1;
    return Padding(
      padding: const EdgeInsets.all(24),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Semantics(
            liveRegion: true,
            child: Text(
              l10n.stepOf(i + 1, steps.length),
              style: TextStyle(color: tokens.onSurfaceMuted),
            ),
          ),
          const SizedBox(height: 8),
          LinearProgressIndicator(value: (i + 1) / steps.length),
          Expanded(
            child: SingleChildScrollView(
              padding: const EdgeInsets.symmetric(vertical: 24),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  if (step.icon != null)
                    Icon(step.icon, size: 56, color: tokens.onSurface),
                  const SizedBox(height: 16),
                  Text(
                    step.title,
                    style: Theme.of(context).textTheme.headlineSmall,
                  ),
                  const SizedBox(height: 12),
                  Text(step.body, style: Theme.of(context).textTheme.bodyLarge),
                ],
              ),
            ),
          ),
          Row(
            children: [
              if (i > 0)
                OutlinedButton(
                  onPressed: () => onStep(i - 1),
                  child: Text(l10n.actionBack),
                )
              else if (onSkip != null)
                TextButton(onPressed: onSkip, child: Text(l10n.actionSkip)),
              const Spacer(),
              FilledButton(
                onPressed: last ? onFinish : () => onStep(i + 1),
                child: Text(
                  last ? (finishLabel ?? l10n.actionDone) : l10n.actionNext,
                ),
              ),
            ],
          ),
        ],
      ),
    );
  }
}
