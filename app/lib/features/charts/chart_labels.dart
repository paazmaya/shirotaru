import '../../core/l10n/generated/app_localizations.dart';
import 'chart_spec.dart';

/// The name of an end in the picker and the legend.
String endName(AppLocalizations l10n, String end) => switch (end) {
  'red' => l10n.endRedName,
  'blue' => l10n.endBlueName,
  _ => l10n.endStick,
};

/// The name of a quantity.
String quantityName(AppLocalizations l10n, String id) => switch (id) {
  'accel_raw' => l10n.qAccelRaw,
  'gyro_raw' => l10n.qGyroRaw,
  'mag_raw' => l10n.qMagRaw,
  'accel_si' => l10n.qAccelSi,
  'gyro_si' => l10n.qGyroSi,
  'mag_si' => l10n.qMagSi,
  'lin_accel' => l10n.qLinAccel,
  'ang_accel' => l10n.qAngAccel,
  'tip_speed' => l10n.qTipSpeed,
  'tip_disagreement' => l10n.qTipDisagreement,
  'mag_disagreement' => l10n.qMagDisagreement,
  'mag_dip' => l10n.qMagDip,
  'mag_trust' => l10n.qMagTrust,
  'yaw_sigma' => l10n.qYawSigma,
  'orientation' => l10n.qOrientation,
  'plane_err' => l10n.qPlaneErr,
  'accuracy' => l10n.qAccuracy,
  _ => id,
};

/// The name of an axis.
String axisName(AppLocalizations l10n, String axis) => switch (axis) {
  'x' => l10n.axisX,
  'y' => l10n.axisY,
  'z' => l10n.axisZ,
  'mag' => l10n.axisMag,
  'roll' => l10n.axisRoll,
  'pitch' => l10n.axisPitch,
  'yaw' => l10n.axisYaw,
  'xy' => l10n.axisXY,
  'xz' => l10n.axisXZ,
  'yz' => l10n.axisYZ,
  _ => axis,
};

/// The full text of a series: end (or "combined"), quantity and axis, spelled
/// out so the legend never relies on colour (plan.md §15.7.5).
String seriesName(AppLocalizations l10n, SeriesPick p) {
  final end = p.end == 'stick' ? l10n.combinedName : endName(l10n, p.end);
  final axis = p.axis.isEmpty ? '' : ' ${axisName(l10n, p.axis)}';
  return '${quantityName(l10n, p.quantity)}$axis ($end)';
}

/// The name of a tips mode.
String tipsName(AppLocalizations l10n, TipsMode m) => switch (m) {
  TipsMode.separate => l10n.tipsSeparate,
  TipsMode.combined => l10n.tipsCombined,
  TipsMode.both => l10n.tipsBoth,
};

/// The message for a refused pick.
String refusalMessage(AppLocalizations l10n, PickRefusal r) => switch (r) {
  PickRefusal.tooManyTraces => l10n.chartsLimitTraces,
  PickRefusal.tooManyUnits => l10n.chartsLimitUnits,
};
