import 'dart:math' as math;

import 'package:intl/intl.dart';

import 'storage/preferences.dart';

/// How one SI unit of the core is shown, following Settings › Units
/// (plan.md §15.7.6, §15.10).
class UnitView {
  /// Creates a view.
  const UnitView(this.label, this.scale);

  /// The text shown after a number, e.g. `°/s`.
  final String label;

  /// Multiplier from the core's unit to the shown unit.
  final double scale;

  /// The shown value of [coreValue].
  double convert(double coreValue) => coreValue * scale;
}

/// The unit choices of the user.
class Units {
  /// Creates the choices.
  const Units({
    this.angleRad = false,
    this.accelG = false,
    this.rateRad = false,
    this.fieldGauss = false,
  });

  /// Reads the choices from the preferences.
  factory Units.of(AppPrefs prefs) => Units(
    angleRad: prefs.get(Prefs.unitAngle) == 'rad',
    accelG: prefs.get(Prefs.unitAccel) == 'g',
    rateRad: prefs.get(Prefs.unitRate) == 'radps',
    fieldGauss: prefs.get(Prefs.unitField) == 'gauss',
  );

  /// Angles in radians instead of degrees.
  final bool angleRad;

  /// Acceleration in g instead of m/s².
  final bool accelG;

  /// Angular rate in rad/s instead of °/s.
  final bool rateRad;

  /// Magnetic field in gauss instead of µT.
  final bool fieldGauss;

  static const double _gravity = 9.80665;

  /// The view of a unit string the core reports (`deg`, `m/s2`, `rad/s`,
  /// `rad/s2`, `uT`, `m/s`, `counts`, `1`, `%`).
  UnitView of(String coreUnit) => switch (coreUnit) {
    'deg' => angleRad ? const UnitView('rad', math.pi / 180) : _deg,
    'm/s2' => accelG ? const UnitView('g', 1 / _gravity) : _mps2,
    'rad/s' => rateRad ? const UnitView('rad/s', 1) : _dps,
    'rad/s2' =>
      rateRad
          ? const UnitView('rad/s²', 1)
          : const UnitView('°/s²', 180 / math.pi),
    'uT' => fieldGauss ? const UnitView('G', 0.01) : _ut,
    'm/s' => const UnitView('m/s', 1),
    '%' => const UnitView('%', 1),
    'counts' => const UnitView('counts', 1),
    '1' => const UnitView('', 1),
    _ => UnitView(coreUnit, 1),
  };

  static const _deg = UnitView('°', 1);
  static const _mps2 = UnitView('m/s²', 1);
  static const _dps = UnitView('°/s', 180 / math.pi);
  static const _ut = UnitView('µT', 1);

  /// Shows [value] of [coreUnit] with a sensible number of decimals, in the
  /// number style of [locale].
  String format(double value, String coreUnit, {String? locale}) {
    final view = of(coreUnit);
    final shown = view.convert(value);
    final abs = shown.abs();
    final decimals = abs >= 100 ? 0 : (abs >= 10 ? 1 : 2);
    final text = NumberFormat.decimalPatternDigits(
      locale: locale,
      decimalDigits: decimals,
    ).format(shown);
    return view.label.isEmpty
        ? text
        : (view.label == '°' || view.label == '%')
        ? '$text${view.label}'
        : '$text ${view.label}';
  }
}
