import 'dart:async';

import 'package:flutter/material.dart';

import '../core/l10n/generated/app_localizations.dart';
import '../core/router/session_list_state.dart';
import '../core/storage/database.dart';
import '../features/sessions/session_labels.dart';

/// Search, filter chips, sort and grouping of the sessions list. Its state
/// lives in the URL and is remembered (plan.md §15.6).
class FilterBar extends StatefulWidget {
  /// Creates the bar.
  const FilterBar({super.key, required this.state, required this.onChanged});

  /// The current state.
  final SessionListState state;

  /// Called with the new state.
  final ValueChanged<SessionListState> onChanged;

  @override
  State<FilterBar> createState() => _FilterBarState();
}

class _FilterBarState extends State<FilterBar> {
  late final TextEditingController _text = TextEditingController(
    text: widget.state.q,
  );
  Timer? _debounce;

  @override
  void didUpdateWidget(FilterBar old) {
    super.didUpdateWidget(old);
    // Keep the field in step with a state that changed from outside (a link,
    // "clear filters"), but not while the user is typing the same text.
    if (widget.state.q != _text.text && widget.state.q != old.state.q) {
      _text.text = widget.state.q;
    }
  }

  @override
  void dispose() {
    _debounce?.cancel();
    _text.dispose();
    super.dispose();
  }

  void _typed(String value) {
    _debounce?.cancel();
    _debounce = Timer(const Duration(milliseconds: 300), () {
      if (mounted) widget.onChanged(widget.state.copyWith(q: value.trim()));
    });
  }

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final s = widget.state;
    return Padding(
      padding: const EdgeInsets.fromLTRB(16, 8, 16, 8),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Expanded(
                child: TextField(
                  controller: _text,
                  onChanged: _typed,
                  textInputAction: TextInputAction.search,
                  decoration: InputDecoration(
                    prefixIcon: const Icon(Icons.search),
                    hintText: l10n.filterSearchHint,
                    isDense: true,
                    suffixIcon: _text.text.isEmpty
                        ? null
                        : IconButton(
                            tooltip: l10n.actionClear,
                            icon: const Icon(Icons.close),
                            onPressed: () {
                              _text.clear();
                              widget.onChanged(s.copyWith(q: ''));
                            },
                          ),
                  ),
                ),
              ),
              PopupMenuButton<SessionSort>(
                tooltip: l10n.sortNewest,
                icon: const Icon(Icons.sort),
                enableFeedback: false,
                initialValue: s.sort,
                onSelected: (v) => widget.onChanged(s.copyWith(sort: v)),
                itemBuilder: (_) => [
                  PopupMenuItem(
                    value: SessionSort.newest,
                    child: Text(l10n.sortNewest),
                  ),
                  PopupMenuItem(
                    value: SessionSort.oldest,
                    child: Text(l10n.sortOldest),
                  ),
                  PopupMenuItem(
                    value: SessionSort.longest,
                    child: Text(l10n.sortLongest),
                  ),
                  PopupMenuItem(
                    value: SessionSort.accuracy,
                    child: Text(l10n.detailAccuracy),
                  ),
                ],
              ),
              PopupMenuButton<SessionGroup>(
                tooltip: l10n.groupDay,
                icon: const Icon(Icons.view_agenda_outlined),
                enableFeedback: false,
                initialValue: s.group,
                onSelected: (v) => widget.onChanged(s.copyWith(group: v)),
                itemBuilder: (_) => [
                  PopupMenuItem(
                    value: SessionGroup.day,
                    child: Text(l10n.groupDay),
                  ),
                  PopupMenuItem(
                    value: SessionGroup.week,
                    child: Text(l10n.groupWeek),
                  ),
                  PopupMenuItem(
                    value: SessionGroup.none,
                    child: Text(l10n.groupNone),
                  ),
                ],
              ),
            ],
          ),
          const SizedBox(height: 4),
          Wrap(
            spacing: 8,
            runSpacing: 4,
            children: [
              for (final mode in const ['free', 'drill', 'follow'])
                FilterChip(
                  avatar: Icon(modeIcon(mode), size: 18),
                  label: Text(modeLabel(l10n, mode)),
                  selected: s.mode == mode,
                  onSelected: (on) => widget.onChanged(
                    on ? s.copyWith(mode: mode) : s.copyWith(clearMode: true),
                  ),
                ),
              FilterChip(
                label: Text(l10n.filterHasGaps),
                selected: s.gaps,
                onSelected: (on) => widget.onChanged(s.copyWith(gaps: on)),
              ),
              if (s.lineage != null)
                InputChip(
                  label: Text(
                    '${l10n.tabLineage}: ${s.lineage!.substring(0, s.lineage!.length < 8 ? s.lineage!.length : 8)}',
                  ),
                  onDeleted: () =>
                      widget.onChanged(s.copyWith(clearLineage: true)),
                ),
            ],
          ),
        ],
      ),
    );
  }
}
