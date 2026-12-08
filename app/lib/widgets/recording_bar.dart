import 'package:flutter/material.dart';
import 'package:shirotaru_ui/shirotaru_ui.dart';

import '../core/l10n/generated/app_localizations.dart';
import 'formatting.dart';

/// `● 03:12 · Stop`, pinned on every screen while a recording runs, so leaving
/// Live never hides that a recording is on (plan.md §15.2). Tapping it returns
/// to Live.
class RecordingBar extends StatelessWidget {
  /// Creates the bar.
  const RecordingBar({
    super.key,
    required this.elapsed,
    required this.onOpen,
    required this.onStop,
  });

  /// Recorded so far.
  final Duration elapsed;

  /// Returns to Live.
  final VoidCallback onOpen;

  /// Stops the recording (the caller asks for confirmation).
  final VoidCallback onStop;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final tokens = ShirotaruTokens.of(context);
    final time = formatDuration(elapsed);
    return Semantics(
      container: true,
      liveRegion: true,
      label: l10n.recordingBarLabel(time),
      child: Material(
        color: tokens.surfaceRaised,
        child: InkWell(
          enableFeedback: false,
          onTap: onOpen,
          child: ConstrainedBox(
            constraints: const BoxConstraints(minHeight: 48),
            child: Padding(
              padding: const EdgeInsets.symmetric(horizontal: 16),
              child: Row(
                children: [
                  Icon(Icons.fiber_manual_record, color: tokens.stickRed),
                  const SizedBox(width: 8),
                  Expanded(
                    child: Text(
                      l10n.recordingBarLabel(time),
                      style: const TextStyle(fontWeight: FontWeight.w700),
                    ),
                  ),
                  TextButton.icon(
                    onPressed: onStop,
                    icon: const Icon(Icons.stop),
                    label: Text(l10n.actionStop),
                  ),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }
}
