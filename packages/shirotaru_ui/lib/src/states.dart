import 'package:flutter/material.dart';

import 'tokens.dart';

/// Explains that there is nothing here yet and offers the next action.
class EmptyState extends StatelessWidget {
  /// Creates the state.
  const EmptyState({
    super.key,
    required this.title,
    this.message,
    this.icon = Icons.inbox_outlined,
    this.actionLabel,
    this.onAction,
  });

  /// What is empty.
  final String title;

  /// What to do about it.
  final String? message;

  /// Illustration.
  final IconData icon;

  /// Label of the action.
  final String? actionLabel;

  /// Called by the action.
  final VoidCallback? onAction;

  @override
  Widget build(BuildContext context) =>
      _Centered(
        icon: icon,
        title: title,
        message: message,
        actionLabel: actionLabel,
        onAction: onAction,
      );
}

/// Explains what failed and how to fix it.
class ErrorState extends StatelessWidget {
  /// Creates the state.
  const ErrorState({
    super.key,
    required this.title,
    this.message,
    this.actionLabel,
    this.onAction,
  });

  /// What went wrong.
  final String title;

  /// How to fix it.
  final String? message;

  /// Label of the action.
  final String? actionLabel;

  /// Called by the action.
  final VoidCallback? onAction;

  @override
  Widget build(BuildContext context) => _Centered(
    icon: Icons.error_outline,
    title: title,
    message: message,
    actionLabel: actionLabel,
    onAction: onAction,
    live: true,
  );
}

/// A spinner with a label.
class LoadingState extends StatelessWidget {
  /// Creates the state.
  const LoadingState({super.key, required this.label});

  /// What is loading, for screen readers and the eye.
  final String label;

  @override
  Widget build(BuildContext context) => Center(
    child: Semantics(
      label: label,
      liveRegion: true,
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          const CircularProgressIndicator(),
          const SizedBox(height: 16),
          Text(label),
        ],
      ),
    ),
  );
}

class _Centered extends StatelessWidget {
  const _Centered({
    required this.icon,
    required this.title,
    required this.message,
    required this.actionLabel,
    required this.onAction,
    this.live = false,
  });

  final IconData icon;
  final String title;
  final String? message;
  final String? actionLabel;
  final VoidCallback? onAction;
  final bool live;

  @override
  Widget build(BuildContext context) {
    final tokens = ShirotaruTokens.of(context);
    return Center(
      child: SingleChildScrollView(
        padding: const EdgeInsets.all(24),
        child: ConstrainedBox(
          constraints: const BoxConstraints(maxWidth: 420),
          child: Semantics(
            liveRegion: live,
            container: true,
            child: Column(
              mainAxisSize: MainAxisSize.min,
              children: [
                Icon(icon, size: 48, color: tokens.onSurfaceMuted),
                const SizedBox(height: 16),
                Text(
                  title,
                  textAlign: TextAlign.center,
                  style: Theme.of(context).textTheme.titleLarge,
                ),
                if (message != null) ...[
                  const SizedBox(height: 8),
                  Text(
                    message!,
                    textAlign: TextAlign.center,
                    style: TextStyle(color: tokens.onSurfaceMuted),
                  ),
                ],
                if (actionLabel != null && onAction != null) ...[
                  const SizedBox(height: 24),
                  FilledButton(
                    onPressed: onAction,
                    child: Text(actionLabel!),
                  ),
                ],
              ],
            ),
          ),
        ),
      ),
    );
  }
}
