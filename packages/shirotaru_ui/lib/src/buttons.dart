import 'package:flutter/material.dart';

/// A session control: at least 72 dp tall, for record, stop and confirm
/// (plan.md §15.8). Touch duplicates the stick button; it never replaces it.
class BigActionButton extends StatelessWidget {
  /// Creates the button.
  const BigActionButton({
    super.key,
    required this.label,
    required this.onPressed,
    this.icon,
    this.tonal = false,
  });

  /// Text of the button.
  final String label;

  /// Called on tap; `null` disables the button.
  final VoidCallback? onPressed;

  /// Optional leading icon.
  final IconData? icon;

  /// A quieter variant for the secondary action.
  final bool tonal;

  @override
  Widget build(BuildContext context) {
    final style = ButtonStyle(
      minimumSize: const WidgetStatePropertyAll(Size(72, 72)),
      enableFeedback: false,
      textStyle: const WidgetStatePropertyAll(
        TextStyle(fontSize: 20, fontWeight: FontWeight.w700),
      ),
    );
    final child = Text(label, textAlign: TextAlign.center);
    return Semantics(
      button: true,
      label: label,
      excludeSemantics: true,
      child: tonal
          ? OutlinedButton.icon(
              style: style,
              onPressed: onPressed,
              icon: icon == null ? null : Icon(icon),
              label: child,
            )
          : FilledButton.icon(
              style: style,
              onPressed: onPressed,
              icon: icon == null ? null : Icon(icon),
              label: child,
            ),
    );
  }
}
