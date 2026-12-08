import 'package:flutter/material.dart';
import 'package:intl/intl.dart';

/// `m:ss`, or `h:mm:ss` from one hour.
String formatDuration(Duration d) {
  final total = d.inSeconds < 0 ? 0 : d.inSeconds;
  final h = total ~/ 3600;
  final m = (total % 3600) ~/ 60;
  final s = total % 60;
  String two(int v) => v.toString().padLeft(2, '0');
  return h > 0 ? '$h:${two(m)}:${two(s)}' : '${two(m)}:${two(s)}';
}

/// A duration in the way the user reads it.
class DurationText extends StatelessWidget {
  /// Creates the text.
  const DurationText(this.duration, {super.key, this.style});

  /// The duration.
  final Duration duration;

  /// Text style.
  final TextStyle? style;

  @override
  Widget build(BuildContext context) =>
      Text(formatDuration(duration), style: style);
}

/// A date and time in the app language.
class DateText extends StatelessWidget {
  /// Creates the text.
  const DateText(this.date, {super.key, this.style, this.timeOnly = false});

  /// The moment, local time.
  final DateTime date;

  /// Text style.
  final TextStyle? style;

  /// Leave out the day.
  final bool timeOnly;

  @override
  Widget build(BuildContext context) {
    final locale = Localizations.localeOf(context).toString();
    final format = timeOnly
        ? DateFormat.Hm(locale)
        : DateFormat.yMMMd(locale).add_Hm();
    return Text(format.format(date), style: style);
  }
}

/// `1 234,5 °` style numbers: [decimals] places in the app language.
String formatNumber(BuildContext context, num value, {int decimals = 1}) {
  final locale = Localizations.localeOf(context).toString();
  return NumberFormat.decimalPatternDigits(
    locale: locale,
    decimalDigits: decimals,
  ).format(value);
}
