import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:intl/intl.dart';
import 'package:shirotaru_ui/shirotaru_ui.dart';
import 'package:uuid/uuid.dart';

import '../../core/l10n/generated/app_localizations.dart';
import '../../core/router/session_list_state.dart';
import '../../core/storage/database.dart';
import '../../core/storage/providers.dart';
import '../analysis/analysis_providers.dart';
import '../sessions/sessions_providers.dart';
import 'chart_labels.dart';
import 'chart_panel.dart';
import 'chart_spec.dart';

/// Saved chart presets by name.
final chartPresetsProvider = StreamProvider<List<ChartPreset>>(
  (ref) => ref.watch(appDatabaseProvider).watchChartPresets(),
);

/// Width from which the controls sit beside the chart.
const sideBySideWidth = 760.0;

/// The series every new chart starts with.
const defaultPick = SeriesPick('stick', 'gyro_si', 'mag');

/// The display name of a session: its name, or its date.
String sessionDisplayName(AppLocalizations l10n, Session s, String locale) =>
    s.name.isNotEmpty
    ? s.name
    : '${l10n.sessionUnnamed} ${DateFormat.yMd(locale).add_Hm().format(DateTime.fromMillisecondsSinceEpoch(s.startedAt))}';

/// Everything around one chart: which sessions, which series, how tips and
/// frames are shown, offsets and presets, then the [ChartPanel] itself.
class ChartWorkspace extends ConsumerWidget {
  /// Creates the workspace for [spec]; [onChanged] receives every edit.
  const ChartWorkspace({
    super.key,
    required this.spec,
    required this.onChanged,
    this.linkCursor = false,
    this.fixedSessions = false,
    this.onPreset,
  });

  /// Called when the user picks a saved preset; by default it replaces the
  /// spec like any other edit.
  final void Function(ChartSpec spec, String id)? onPreset;

  /// The current chart.
  final ChartSpec spec;

  /// Called with the edited spec.
  final ValueChanged<ChartSpec> onChanged;

  /// Share the cursor with the replay (a single session).
  final bool linkCursor;

  /// The session list cannot be edited (a session's own Chart tab).
  final bool fixedSessions;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l10n = AppLocalizations.of(context);
    final locale = Localizations.localeOf(context).toString();
    final names = <String, String>{};
    final opened = <OpenedSession>[];
    var loading = false;
    for (final id in spec.sessionIds) {
      final row = ref.watch(sessionProvider(id)).value;
      if (row != null) names[id] = sessionDisplayName(l10n, row, locale);
      final o = ref.watch(openedSessionProvider(id));
      if (o.isLoading) loading = true;
      if (o.value != null) opened.add(o.value!);
    }
    Widget controls({required bool wide}) => _Controls(
      spec: spec,
      names: names,
      onChanged: onChanged,
      fixedSessions: fixedSessions,
      onPreset: onPreset ?? (spec, _) => onChanged(spec),
      wide: wide,
    );
    final panel = loading
        ? LoadingState(label: l10n.loading)
        : ChartPanel(
            spec: spec,
            sessions: opened,
            names: names,
            linkCursor: linkCursor && opened.length == 1,
          );
    // The room that counts is the pane's, not the window's: beside the
    // session list the chart gets only half of a wide window.
    return LayoutBuilder(
      builder: (context, c) {
        if (c.maxWidth >= sideBySideWidth) {
          return Row(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              SizedBox(
                width: 340,
                child: SingleChildScrollView(child: controls(wide: true)),
              ),
              const VerticalDivider(width: 1),
              Expanded(child: panel),
            ],
          );
        }
        return Column(
          children: [
            ConstrainedBox(
              constraints: BoxConstraints(maxHeight: c.maxHeight * 0.45),
              child: SingleChildScrollView(child: controls(wide: false)),
            ),
            Expanded(child: panel),
          ],
        );
      },
    );
  }
}

class _Controls extends StatelessWidget {
  const _Controls({
    required this.spec,
    required this.names,
    required this.onChanged,
    required this.fixedSessions,
    required this.onPreset,
    required this.wide,
  });

  final ChartSpec spec;
  final Map<String, String> names;
  final ValueChanged<ChartSpec> onChanged;
  final bool fixedSessions;
  final void Function(ChartSpec spec, String id) onPreset;

  /// The controls sit beside the chart, so the options show in place.
  final bool wide;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final messenger = ScaffoldMessenger.of(context);
    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 4),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          if (!fixedSessions) ...[
            Text(
              l10n.chartsSessions,
              style: Theme.of(context).textTheme.labelLarge,
            ),
            Wrap(
              spacing: 8,
              children: [
                for (final id in spec.sessionIds)
                  InputChip(
                    label: Text(names[id] ?? id),
                    deleteButtonTooltipMessage: l10n.chartsRemoveSession(
                      names[id] ?? id,
                    ),
                    onDeleted: () => onChanged(
                      spec.copyWith(
                        sessionIds: [...spec.sessionIds]..remove(id),
                      ),
                    ),
                  ),
                ActionChip(
                  avatar: const Icon(Icons.add),
                  label: Text(l10n.chartsAddSession),
                  onPressed: () async {
                    if (spec.sessionIds.length >= maxSessions) {
                      messenger
                        ..hideCurrentSnackBar()
                        ..showSnackBar(
                          SnackBar(content: Text(l10n.chartsLimitSessions)),
                        );
                      return;
                    }
                    final id = await showModalBottomSheet<String>(
                      context: context,
                      showDragHandle: true,
                      isScrollControlled: true,
                      builder: (_) => _SessionPicker(exclude: spec.sessionIds),
                    );
                    if (id != null) {
                      onChanged(
                        spec.copyWith(sessionIds: [...spec.sessionIds, id]),
                      );
                    }
                  },
                ),
              ],
            ),
          ],
          Text(
            l10n.chartsSeries,
            style: Theme.of(context).textTheme.labelLarge,
          ),
          Wrap(
            spacing: 8,
            children: [
              for (final p in spec.picks)
                InputChip(
                  label: Text(seriesName(l10n, p)),
                  onDeleted: () => onChanged(
                    spec.copyWith(picks: [...spec.picks]..remove(p)),
                  ),
                ),
              ActionChip(
                avatar: const Icon(Icons.tune),
                label: Text(l10n.chartsPickerTitle),
                onPressed: () => showModalBottomSheet<void>(
                  context: context,
                  showDragHandle: true,
                  isScrollControlled: true,
                  builder: (_) =>
                      _SeriesPicker(spec: spec, onChanged: onChanged),
                ),
              ),
              if (!wide)
                ActionChip(
                  avatar: const Icon(Icons.settings_outlined),
                  label: Text(l10n.chartsOptions),
                  onPressed: () => showModalBottomSheet<void>(
                    context: context,
                    showDragHandle: true,
                    isScrollControlled: true,
                    builder: (sheet) => SafeArea(
                      child: SingleChildScrollView(
                        padding: const EdgeInsets.fromLTRB(16, 0, 16, 16),
                        child: _OptionsPanel(
                          spec: spec,
                          names: names,
                          onChanged: onChanged,
                          onPreset: (next, id) {
                            Navigator.of(sheet).pop();
                            onPreset(next, id);
                          },
                        ),
                      ),
                    ),
                  ),
                ),
            ],
          ),
          if (wide)
            _OptionsPanel(
              spec: spec,
              names: names,
              onChanged: onChanged,
              onPreset: onPreset,
            ),
        ],
      ),
    );
  }
}

/// Tips, frame, X axis, offsets and presets. It keeps its own copy of the
/// spec so it stays right inside a bottom sheet, which the page behind cannot
/// rebuild.
class _OptionsPanel extends ConsumerStatefulWidget {
  const _OptionsPanel({
    required this.spec,
    required this.names,
    required this.onChanged,
    required this.onPreset,
  });

  final ChartSpec spec;
  final Map<String, String> names;
  final ValueChanged<ChartSpec> onChanged;
  final void Function(ChartSpec spec, String id) onPreset;

  @override
  ConsumerState<_OptionsPanel> createState() => _OptionsPanelState();
}

class _OptionsPanelState extends ConsumerState<_OptionsPanel> {
  late ChartSpec _spec = widget.spec;

  @override
  void didUpdateWidget(_OptionsPanel old) {
    super.didUpdateWidget(old);
    if (old.spec != widget.spec) _spec = widget.spec;
  }

  void _apply(ChartSpec next) {
    setState(() => _spec = next);
    widget.onChanged(next);
  }

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final spec = _spec;
    final hasVector = spec.picks.any(
      (p) => (p.info?.axes.contains('x') ?? false) && !p.isRaw,
    );
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        const SizedBox(height: 8),
        Wrap(
          spacing: 16,
          runSpacing: 8,
          crossAxisAlignment: WrapCrossAlignment.center,
          children: [
            _Choice<TipsMode>(
              label: l10n.tipsLabel,
              values: TipsMode.values,
              value: spec.tips,
              name: (m) => tipsName(l10n, m),
              onChanged: (m) => _apply(spec.copyWith(tips: m)),
            ),
            if (hasVector)
              _Choice<ChartFrame>(
                label: l10n.frameLabel,
                values: ChartFrame.values,
                value: spec.frame,
                name: (f) =>
                    f == ChartFrame.room ? l10n.frameRoom : l10n.frameBody,
                onChanged: (f) => _apply(spec.copyWith(frame: f)),
              ),
            _XAxisMenu(spec: spec, onChanged: _apply),
          ],
        ),
        if (spec.sessionIds.length > 1)
          _Offsets(spec: spec, names: widget.names, onChanged: _apply),
        Wrap(
          spacing: 8,
          children: [
            TextButton.icon(
              icon: const Icon(Icons.bookmark_add_outlined),
              label: Text(l10n.chartsSavePreset),
              onPressed: spec.picks.isEmpty ? null : _savePreset,
            ),
            _PresetsMenu(spec: spec, onPreset: widget.onPreset),
          ],
        ),
      ],
    );
  }

  Future<void> _savePreset() async {
    final l10n = AppLocalizations.of(context);
    final messenger = ScaffoldMessenger.of(context);
    final db = ref.read(appDatabaseProvider);
    final clock = ref.read(clockProvider);
    final json = _spec.toJson();
    final name = await showDialog<String>(
      context: context,
      builder: (context) => const _NameDialog(),
    );
    if (name == null || name.trim().isEmpty) return;
    await db.putChartPreset(
      id: const Uuid().v4(),
      name: name.trim(),
      json: json,
      nowMs: clock().millisecondsSinceEpoch,
    );
    messenger
      ..hideCurrentSnackBar()
      ..showSnackBar(SnackBar(content: Text(l10n.chartsPresetSaved)));
  }
}

class _NameDialog extends StatefulWidget {
  const _NameDialog();

  @override
  State<_NameDialog> createState() => _NameDialogState();
}

class _NameDialogState extends State<_NameDialog> {
  final _controller = TextEditingController();

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    return AlertDialog(
      title: Text(l10n.chartsSavePreset),
      content: TextField(
        controller: _controller,
        autofocus: true,
        decoration: InputDecoration(labelText: l10n.chartsPresetName),
        onSubmitted: (v) => Navigator.of(context).pop(v),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.of(context).pop(),
          child: Text(l10n.actionCancel),
        ),
        FilledButton(
          onPressed: () => Navigator.of(context).pop(_controller.text),
          child: Text(l10n.actionDone),
        ),
      ],
    );
  }
}

class _PresetsMenu extends ConsumerWidget {
  const _PresetsMenu({required this.spec, required this.onPreset});

  final ChartSpec spec;
  final void Function(ChartSpec spec, String id) onPreset;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l10n = AppLocalizations.of(context);
    final presets = ref.watch(chartPresetsProvider).value ?? const [];
    if (presets.isEmpty) return const SizedBox.shrink();
    return MenuAnchor(
      menuChildren: [
        for (final p in presets)
          MenuItemButton(
            onPressed: () {
              onPreset(
                ChartSpec.fromJson(p.json, sessionIds: spec.sessionIds),
                p.id,
              );
            },
            child: Text(p.name),
          ),
      ],
      builder: (context, controller, child) => TextButton.icon(
        icon: const Icon(Icons.bookmarks_outlined),
        label: Text(l10n.chartsPresets),
        onPressed: () =>
            controller.isOpen ? controller.close() : controller.open(),
      ),
    );
  }
}

class _Choice<T> extends StatelessWidget {
  const _Choice({
    required this.label,
    required this.values,
    required this.value,
    required this.name,
    required this.onChanged,
  });

  final String label;
  final List<T> values;
  final T value;
  final String Function(T) name;
  final ValueChanged<T> onChanged;

  @override
  Widget build(BuildContext context) => Column(
    crossAxisAlignment: CrossAxisAlignment.start,
    mainAxisSize: MainAxisSize.min,
    children: [
      Text(label, style: Theme.of(context).textTheme.labelLarge),
      SegmentedButton<T>(
        showSelectedIcon: false,
        segments: [
          for (final v in values) ButtonSegment(value: v, label: Text(name(v))),
        ],
        selected: {value},
        onSelectionChanged: (s) => onChanged(s.first),
      ),
    ],
  );
}

class _XAxisMenu extends StatelessWidget {
  const _XAxisMenu({required this.spec, required this.onChanged});

  final ChartSpec spec;
  final ValueChanged<ChartSpec> onChanged;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    // The X axis can be time or any series that is also a Y series' kind.
    final options = <String>['time', ...spec.picks.map((p) => p.key)];
    if (spec.isScatter && !options.contains(spec.x)) options.add(spec.x);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      mainAxisSize: MainAxisSize.min,
      children: [
        Text(l10n.chartsXAxis, style: Theme.of(context).textTheme.labelLarge),
        ConstrainedBox(
          constraints: const BoxConstraints(maxWidth: 280),
          child: DropdownButton<String>(
            isExpanded: true,
            value: spec.x,
            items: [
              for (final o in options)
                DropdownMenuItem(
                  value: o,
                  child: Text(
                    o == 'time'
                        ? l10n.chartsXTime
                        : seriesName(l10n, SeriesPick.parse(o)!),
                  ),
                ),
            ],
            onChanged: (v) => onChanged(spec.copyWith(x: v)),
          ),
        ),
      ],
    );
  }
}

class _Offsets extends StatelessWidget {
  const _Offsets({
    required this.spec,
    required this.names,
    required this.onChanged,
  });

  final ChartSpec spec;
  final Map<String, String> names;
  final ValueChanged<ChartSpec> onChanged;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    return Wrap(
      spacing: 12,
      children: [
        for (final id in spec.sessionIds.skip(1))
          SizedBox(
            width: 180,
            child: TextFormField(
              key: ValueKey('offset-$id'),
              initialValue: '${spec.offsets[id] ?? 0}',
              keyboardType: const TextInputType.numberWithOptions(
                decimal: true,
                signed: true,
              ),
              decoration: InputDecoration(
                labelText: l10n.chartsOffset(names[id] ?? id),
                suffixText: 's',
              ),
              onFieldSubmitted: (v) {
                final value = double.tryParse(v.replaceAll(',', '.'));
                if (value == null) return;
                onChanged(spec.copyWith(offsets: {...spec.offsets, id: value}));
              },
            ),
          ),
      ],
    );
  }
}

class _SessionPicker extends ConsumerWidget {
  const _SessionPicker({required this.exclude});

  final List<String> exclude;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l10n = AppLocalizations.of(context);
    final locale = Localizations.localeOf(context).toString();
    final rows = ref.watch(sessionsProvider(const SessionListState())).value;
    final choices = [
      for (final s in rows ?? const <Session>[])
        if (!exclude.contains(s.id)) s,
    ];
    return SafeArea(
      child: ConstrainedBox(
        constraints: BoxConstraints(
          maxHeight: MediaQuery.sizeOf(context).height * 0.7,
        ),
        child: choices.isEmpty
            ? Padding(
                padding: const EdgeInsets.all(24),
                child: Text(l10n.sessionsEmptyWebTitle),
              )
            : ListView(
                shrinkWrap: true,
                children: [
                  for (final s in choices)
                    ListTile(
                      title: Text(sessionDisplayName(l10n, s, locale)),
                      onTap: () => Navigator.of(context).pop(s.id),
                    ),
                ],
              ),
      ),
    );
  }
}

class _SeriesPicker extends StatefulWidget {
  const _SeriesPicker({required this.spec, required this.onChanged});

  final ChartSpec spec;
  final ValueChanged<ChartSpec> onChanged;

  @override
  State<_SeriesPicker> createState() => _SeriesPickerState();
}

class _SeriesPickerState extends State<_SeriesPicker> {
  late ChartSpec _spec = widget.spec;

  void _toggle(SeriesPick p) {
    final l10n = AppLocalizations.of(context);
    if (_spec.picks.contains(p)) {
      setState(
        () => _spec = _spec.copyWith(picks: [..._spec.picks]..remove(p)),
      );
    } else {
      final why = _spec.refusal(p);
      if (why != null) {
        ScaffoldMessenger.of(context)
          ..hideCurrentSnackBar()
          ..showSnackBar(SnackBar(content: Text(refusalMessage(l10n, why))));
        return;
      }
      setState(() => _spec = _spec.copyWith(picks: [..._spec.picks, p]));
    }
    widget.onChanged(_spec);
  }

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final tips = _spec.tips;
    return SafeArea(
      child: ConstrainedBox(
        constraints: BoxConstraints(
          maxHeight: MediaQuery.sizeOf(context).height * 0.8,
        ),
        child: ListView(
          shrinkWrap: true,
          padding: const EdgeInsets.fromLTRB(16, 0, 16, 16),
          children: [
            Text(
              l10n.chartsPickerTitle,
              style: Theme.of(context).textTheme.titleMedium,
            ),
            if (tips == TipsMode.combined)
              Padding(
                padding: const EdgeInsets.only(top: 4),
                child: Text(l10n.chartsRawHidden),
              ),
            for (final q in quantityCatalog) ...[
              const SizedBox(height: 12),
              Text(
                quantityName(l10n, q.id),
                style: Theme.of(context).textTheme.labelLarge,
              ),
              Wrap(
                spacing: 8,
                children: [
                  for (final end in _endsFor(q, tips))
                    for (final axis in (q.axes.isEmpty ? const [''] : q.axes))
                      FilterChip(
                        key: ValueKey(
                          'pick-${SeriesPick(end, q.id, axis).key}',
                        ),
                        label: Text(
                          [
                            if (q.ends.length > 1)
                              end == 'stick'
                                  ? l10n.combinedName
                                  : endName(l10n, end),
                            if (axis.isNotEmpty) axisName(l10n, axis),
                          ].join(' '),
                        ),
                        selected: _spec.picks.contains(
                          SeriesPick(end, q.id, axis),
                        ),
                        onSelected: (_) => _toggle(SeriesPick(end, q.id, axis)),
                      ),
                ],
              ),
            ],
          ],
        ),
      ),
    );
  }

  /// In Combined mode the end dimension collapses to "stick"; raw counts have
  /// no stick form and are not offered.
  List<String> _endsFor(QuantityInfo q, TipsMode tips) {
    if (tips == TipsMode.combined) {
      if (q.unit == 'counts') return const [];
      if (q.hasCombined) return const ['stick'];
    }
    return q.ends;
  }
}
