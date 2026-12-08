import 'package:flutter/material.dart';
import 'package:shirotaru_ui/shirotaru_ui.dart';

import '../core/l10n/generated/app_localizations.dart';
import '../core/storage/database.dart';
import '../features/sessions/session_labels.dart';
import 'formatting.dart';

/// One row of the sessions list: date, duration, mode (icon and text), name,
/// accuracy and the gap, interrupted and imported flags (plan.md §15.6).
class SessionTile extends StatelessWidget {
  /// Creates the tile.
  const SessionTile({
    super.key,
    required this.session,
    required this.onTap,
    this.onLongPress,
    this.selected = false,
    this.selecting = false,
  });

  /// The row.
  final Session session;

  /// Opens the session, or toggles it while selecting.
  final VoidCallback onTap;

  /// Starts selecting.
  final VoidCallback? onLongPress;

  /// Part of the selection.
  final bool selected;

  /// A selection is in progress; a checkbox replaces the mode icon.
  final bool selecting;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final tokens = ShirotaruTokens.of(context);
    final name = session.name.isEmpty ? l10n.sessionUnnamed : session.name;
    final accuracy = session.accuracySummary;
    final flags = [
      if (session.gapCount > 0) l10n.sessionFlagGaps,
      if (session.interrupted) l10n.sessionFlagInterrupted,
      if (session.importedAt != null) l10n.sessionFlagImported,
    ];
    final mode = modeLabel(l10n, session.mode);
    return Semantics(
      selected: selected,
      child: ListTile(
        enableFeedback: false,
        selected: selected,
        minTileHeight: 72,
        leading: selecting
            ? Icon(selected ? Icons.check_box : Icons.check_box_outline_blank)
            : Icon(modeIcon(session.mode)),
        title: Text(name),
        subtitle: Wrap(
          spacing: 12,
          crossAxisAlignment: WrapCrossAlignment.center,
          children: [
            DateText(
              DateTime.fromMillisecondsSinceEpoch(session.startedAt),
              style: TextStyle(color: tokens.onSurfaceMuted),
            ),
            DurationText(
              Duration(milliseconds: session.durationMs),
              style: TextStyle(color: tokens.onSurfaceMuted),
            ),
            Text(mode, style: TextStyle(color: tokens.onSurfaceMuted)),
            for (final f in flags)
              Text(
                f,
                style: TextStyle(
                  color: tokens.onSurface,
                  fontWeight: FontWeight.w600,
                ),
              ),
          ],
        ),
        trailing: accuracy == null
            ? null
            : Text(
                l10n.valuePercent(accuracy.round()),
                style: const TextStyle(fontWeight: FontWeight.w700),
              ),
        onTap: onTap,
        onLongPress: onLongPress,
      ),
    );
  }
}
