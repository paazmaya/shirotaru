import 'package:flutter/material.dart';

import 'tokens.dart';

/// A non-blocking notice: icon, text and at most one action (plan.md §15.6).
/// Status uses `onSurface` text and an icon, not a new colour.
class AppBanner extends StatelessWidget {
  /// Creates a banner.
  const AppBanner({
    super.key,
    required this.icon,
    required this.message,
    this.actionLabel,
    this.onAction,
  });

  /// Leading icon.
  final IconData icon;

  /// The text.
  final String message;

  /// Label of the action, if any.
  final String? actionLabel;

  /// Called by the action.
  final VoidCallback? onAction;

  @override
  Widget build(BuildContext context) {
    final tokens = ShirotaruTokens.of(context);
    return Semantics(
      liveRegion: true,
      container: true,
      child: Material(
        color: tokens.surfaceRaised,
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(12),
          side: BorderSide(color: tokens.onSurfaceMuted),
        ),
        child: Padding(
          padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 8),
          child: Row(
            children: [
              Icon(icon, color: tokens.onSurface),
              const SizedBox(width: 12),
              Expanded(
                child: Text(
                  message,
                  style: TextStyle(color: tokens.onSurface),
                ),
              ),
              if (actionLabel != null && onAction != null)
                TextButton(onPressed: onAction, child: Text(actionLabel!)),
            ],
          ),
        ),
      ),
    );
  }
}
