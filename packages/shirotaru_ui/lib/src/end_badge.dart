import 'package:flutter/material.dart';

import 'tokens.dart';

/// Which stick end.
enum StickEnd {
  /// The red end.
  red,

  /// The blue end.
  blue,
}

/// An end shown with colour, a letter and a marker shape (● red, ○ blue), so
/// colour is never the only cue (plan.md §15.8).
class EndBadge extends StatelessWidget {
  /// Creates a badge. [letter] and [name] come from the localisation.
  const EndBadge({
    super.key,
    required this.end,
    required this.letter,
    required this.name,
    this.showName = false,
  });

  /// The end.
  final StickEnd end;

  /// Localised letter (R/B, P/S, 赤/青).
  final String letter;

  /// Localised name for screen readers and, when [showName], for the eye.
  final String name;

  /// Appends [name] to the letter.
  final bool showName;

  @override
  Widget build(BuildContext context) {
    final tokens = ShirotaruTokens.of(context);
    final color = end == StickEnd.red ? tokens.stickRed : tokens.stickBlue;
    final filled = end == StickEnd.red;
    return Semantics(
      label: name,
      excludeSemantics: true,
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          Container(
            width: 14,
            height: 14,
            decoration: BoxDecoration(
              shape: BoxShape.circle,
              color: filled ? color : Colors.transparent,
              border: Border.all(color: color, width: 2),
            ),
          ),
          const SizedBox(width: 6),
          Text(
            showName ? '$letter · $name' : letter,
            style: TextStyle(color: color, fontWeight: FontWeight.w700),
          ),
        ],
      ),
    );
  }
}

/// Both ends side by side.
class EndLegend extends StatelessWidget {
  /// Creates the legend.
  const EndLegend({
    super.key,
    required this.redLetter,
    required this.redName,
    required this.blueLetter,
    required this.blueName,
  });

  /// Letter of the red end.
  final String redLetter;

  /// Name of the red end.
  final String redName;

  /// Letter of the blue end.
  final String blueLetter;

  /// Name of the blue end.
  final String blueName;

  @override
  Widget build(BuildContext context) => Wrap(
    spacing: 16,
    runSpacing: 4,
    children: [
      EndBadge(
        end: StickEnd.red,
        letter: redLetter,
        name: redName,
        showName: true,
      ),
      EndBadge(
        end: StickEnd.blue,
        letter: blueLetter,
        name: blueName,
        showName: true,
      ),
    ],
  );
}
