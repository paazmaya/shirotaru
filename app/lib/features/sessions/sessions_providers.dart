import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../core/router/session_list_state.dart';
import '../../core/storage/database.dart';
import '../../core/storage/preferences.dart';
import '../../core/storage/providers.dart';

/// The sessions matching a list state, live.
final sessionsProvider = StreamProvider.family<List<Session>, SessionListState>(
  (ref, state) => ref.watch(sessionRepositoryProvider).watch(state.toQuery()),
);

/// One session, live; `null` when it is not on this device.
final sessionProvider = StreamProvider.family<Session?, String>(
  (ref, id) => ref.watch(sessionRepositoryProvider).watchOne(id),
);

/// The list state to show: the URL's parameters when it has any, otherwise
/// the one the user left (plan.md §15.3, "URL, then saved, then defaults").
SessionListState effectiveListState(
  Map<String, String> urlParams,
  AppPrefs prefs,
) => SessionListState.fromParams(
  urlParams.isEmpty ? prefs.get(Prefs.sessionFilters) : urlParams,
);

/// Where the list was scrolled to, so wide layouts keep their place when the
/// detail pane changes.
final sessionsScrollOffsetProvider =
    NotifierProvider<SessionsScrollOffset, double>(SessionsScrollOffset.new);

/// Holder of the list's scroll offset.
class SessionsScrollOffset extends Notifier<double> {
  @override
  double build() => 0;

  /// Remembers the offset.
  void remember(double offset) => state = offset;
}
