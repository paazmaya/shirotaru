import 'package:flutter/foundation.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

/// Whether the app runs in a browser. Screens read this instead of `kIsWeb`
/// so tests can check both layouts (plan.md §15.5: layout follows what is
/// available, and the browser build has fewer destinations).
final isWebProvider = Provider<bool>((ref) => kIsWeb);
