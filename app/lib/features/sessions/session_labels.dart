import 'package:flutter/material.dart';

import '../../core/l10n/generated/app_localizations.dart';

/// The name of a session mode.
String modeLabel(AppLocalizations l10n, String mode) => switch (mode) {
  'drill' => l10n.modeDrill,
  'follow' => l10n.modeFollow,
  _ => l10n.modeFree,
};

/// The icon of a session mode.
IconData modeIcon(String mode) => switch (mode) {
  'drill' => Icons.gps_fixed,
  'follow' => Icons.route_outlined,
  _ => Icons.sports_martial_arts_outlined,
};
