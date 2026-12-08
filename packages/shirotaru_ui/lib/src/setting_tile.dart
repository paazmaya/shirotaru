import 'package:flutter/material.dart';

import 'tokens.dart';

/// A switch row. The same tile is embedded elsewhere as a shortcut.
class SwitchSettingTile extends StatelessWidget {
  /// Creates the tile.
  const SwitchSettingTile({
    super.key,
    required this.title,
    required this.value,
    required this.onChanged,
    this.help,
  });

  /// Setting name.
  final String title;

  /// Help text under the name.
  final String? help;

  /// Current value.
  final bool value;

  /// Called with the new value.
  final ValueChanged<bool> onChanged;

  @override
  Widget build(BuildContext context) => SwitchListTile(
    title: Text(title),
    subtitle: help == null ? null : Text(help!),
    value: value,
    onChanged: onChanged,
  );
}

/// A slider row with its value shown as text.
class SliderSettingTile extends StatelessWidget {
  /// Creates the tile.
  const SliderSettingTile({
    super.key,
    required this.title,
    required this.value,
    required this.min,
    required this.max,
    required this.valueLabel,
    required this.onChanged,
    this.divisions,
    this.help,
  });

  /// Setting name.
  final String title;

  /// Help text.
  final String? help;

  /// Current value.
  final double value;

  /// Lowest value.
  final double min;

  /// Highest value.
  final double max;

  /// Steps, if discrete.
  final int? divisions;

  /// The value as the user reads it, with its unit.
  final String valueLabel;

  /// Called with the new value.
  final ValueChanged<double> onChanged;

  @override
  Widget build(BuildContext context) {
    final tokens = ShirotaruTokens.of(context);
    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          // A Wrap, not a Row: at 200 % text the value moves under the name
          // instead of overflowing (plan.md §15.5).
          Wrap(
            alignment: WrapAlignment.spaceBetween,
            crossAxisAlignment: WrapCrossAlignment.center,
            spacing: 12,
            runSpacing: 2,
            children: [
              Text(title, style: Theme.of(context).textTheme.bodyLarge),
              Text(
                valueLabel,
                style: const TextStyle(fontWeight: FontWeight.w700),
              ),
            ],
          ),
          if (help != null)
            Text(help!, style: TextStyle(color: tokens.onSurfaceMuted)),
          Slider(
            value: value.clamp(min, max),
            min: min,
            max: max,
            divisions: divisions,
            label: valueLabel,
            semanticFormatterCallback: (_) => '$title $valueLabel',
            onChanged: onChanged,
          ),
        ],
      ),
    );
  }
}

/// One option of a [ChoiceSettingTile].
class SettingChoice<T> {
  /// Creates an option.
  const SettingChoice(this.value, this.label);

  /// The value stored.
  final T value;

  /// What the user reads.
  final String label;
}

/// A row that chooses one of a few values.
class ChoiceSettingTile<T> extends StatelessWidget {
  /// Creates the tile.
  const ChoiceSettingTile({
    super.key,
    required this.title,
    required this.value,
    required this.choices,
    required this.onChanged,
    this.help,
  });

  /// Setting name.
  final String title;

  /// Help text.
  final String? help;

  /// Current value.
  final T value;

  /// The options.
  final List<SettingChoice<T>> choices;

  /// Called with the new value.
  final ValueChanged<T> onChanged;

  @override
  Widget build(BuildContext context) {
    final tokens = ShirotaruTokens.of(context);
    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(title, style: Theme.of(context).textTheme.bodyLarge),
          if (help != null)
            Text(help!, style: TextStyle(color: tokens.onSurfaceMuted)),
          const SizedBox(height: 8),
          Wrap(
            spacing: 8,
            runSpacing: 8,
            children: [
              for (final c in choices)
                ChoiceChip(
                  label: Text(c.label),
                  selected: c.value == value,
                  showCheckmark: true,
                  onSelected: (_) => onChanged(c.value),
                ),
            ],
          ),
        ],
      ),
    );
  }
}

/// A row that opens another page.
class NavSettingTile extends StatelessWidget {
  /// Creates the tile.
  const NavSettingTile({
    super.key,
    required this.title,
    required this.onTap,
    this.help,
    this.icon,
  });

  /// Setting or page name.
  final String title;

  /// Help text.
  final String? help;

  /// Leading icon.
  final IconData? icon;

  /// Opens the page.
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) => ListTile(
    leading: icon == null ? null : Icon(icon),
    title: Text(title),
    subtitle: help == null ? null : Text(help!),
    trailing: const Icon(Icons.chevron_right),
    enableFeedback: false,
    onTap: onTap,
  );
}
