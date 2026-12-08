import 'package:flutter/material.dart';

import '../core/l10n/generated/app_localizations.dart';
import '../core/storage/session_repository.dart';

/// Shows [message] with an Undo action for the length of the undo window
/// instead of asking for confirmation (plan.md §15.9).
void showUndoSnackBar(
  BuildContext context, {
  required String message,
  required VoidCallback onUndo,
}) {
  final l10n = AppLocalizations.of(context);
  ScaffoldMessenger.of(context)
    ..hideCurrentSnackBar()
    ..showSnackBar(
      SnackBar(
        content: Text(message),
        duration: undoWindow,
        action: SnackBarAction(label: l10n.actionUndo, onPressed: onUndo),
      ),
    );
}
