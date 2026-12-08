import 'dart:async';

import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:shirotaru_ui/shirotaru_ui.dart';

import '../../core/l10n/generated/app_localizations.dart';
import '../../core/storage/preferences.dart';
import '../../core/storage/providers.dart';

/// One setting: where it lives, how it is found by search and how it looks.
/// The same widget is embedded elsewhere as a shortcut (plan.md §15.7.6).
@immutable
class SettingEntry {
  /// Creates an entry.
  const SettingEntry({
    required this.section,
    required this.id,
    required this.title,
    required this.help,
    required this.keywords,
    required this.build,
    this.mobileOnly = false,
  });

  /// One of `settingsSections`.
  final String section;

  /// Stable id.
  final String id;

  /// Localised name.
  final String title;

  /// Localised help text.
  final String? help;

  /// Extra words that find the setting in the current language.
  final List<String> keywords;

  /// Not shown in the browser.
  final bool mobileOnly;

  /// The tile.
  final Widget Function(BuildContext context) build;

  /// Whether [query] matches the name, help or a keyword.
  bool matches(String query) {
    final q = query.trim().toLowerCase();
    if (q.isEmpty) return true;
    return [
      title,
      help ?? '',
      ...keywords,
    ].any((t) => t.toLowerCase().contains(q));
  }
}

/// A switch tied to a boolean preference.
class PrefSwitchTile extends ConsumerWidget {
  /// Creates the tile.
  const PrefSwitchTile({
    super.key,
    required this.prefKey,
    required this.title,
    this.help,
  });

  /// The preference.
  final PrefKey<bool> prefKey;

  /// Name.
  final String title;

  /// Help text.
  final String? help;

  @override
  Widget build(BuildContext context, WidgetRef ref) => SwitchSettingTile(
    title: title,
    help: help,
    value: ref.watch(prefsProvider).get(prefKey),
    onChanged: (v) => ref.read(prefsProvider.notifier).setValue(prefKey, v),
  );
}

/// A choice tied to a preference.
class PrefChoiceTile<T> extends ConsumerWidget {
  /// Creates the tile.
  const PrefChoiceTile({
    super.key,
    required this.prefKey,
    required this.title,
    required this.choices,
    this.help,
  });

  /// The preference.
  final PrefKey<T> prefKey;

  /// Name.
  final String title;

  /// Help text.
  final String? help;

  /// Options.
  final List<SettingChoice<T>> choices;

  @override
  Widget build(BuildContext context, WidgetRef ref) => ChoiceSettingTile<T>(
    title: title,
    help: help,
    value: ref.watch(prefsProvider).get(prefKey),
    choices: choices,
    onChanged: (v) => ref.read(prefsProvider.notifier).setValue(prefKey, v),
  );
}

/// A slider tied to a numeric preference.
class PrefSliderTile extends ConsumerWidget {
  /// Creates the tile.
  const PrefSliderTile({
    super.key,
    required this.prefKey,
    required this.title,
    required this.min,
    required this.max,
    required this.label,
    this.help,
    this.divisions,
  });

  /// The preference, an `int` or a `double`.
  final PrefKey<num> prefKey;

  /// Name.
  final String title;

  /// Help text.
  final String? help;

  /// Lowest value.
  final double min;

  /// Highest value.
  final double max;

  /// Steps.
  final int? divisions;

  /// The value as the user reads it.
  final String Function(num value) label;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final value = ref.watch(prefsProvider).get(prefKey);
    return SliderSettingTile(
      title: title,
      help: help,
      value: value.toDouble(),
      min: min,
      max: max,
      divisions: divisions,
      valueLabel: label(value),
      onChanged: (v) {
        final next = prefKey.defaultValue is int ? v.round() : v;
        ref.read(prefsProvider.notifier).setValue<num>(prefKey, next);
      },
    );
  }
}

/// The accuracy setting: the margin presented as accuracy %, with its degrees
/// (plan.md §2.4, decision D11). Also used as the Live shortcut.
class AccuracyTile extends ConsumerWidget {
  /// Creates the tile.
  const AccuracyTile({super.key, this.title, this.help});

  /// Overrides the name.
  final String? title;

  /// Overrides the help text.
  final String? help;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l10n = AppLocalizations.of(context);
    final margin = ref.watch(prefsProvider).get(Prefs.marginPct);
    String text(int m) {
      // The core owns the formula; before it is loaded the same numbers come
      // from the plan's definition (45° reference).
      final accuracy = 100 - m;
      final degrees = 45 * m / 100;
      return l10n.accuracyValue(accuracy, degrees.toStringAsFixed(1));
    }

    return SliderSettingTile(
      title: title ?? l10n.settingMargin,
      help: help ?? l10n.settingMarginHelp,
      // The slider moves accuracy; the stored value is the margin.
      value: (100 - margin).toDouble(),
      min: 0,
      max: 99,
      divisions: 99,
      valueLabel: text(margin),
      onChanged: (v) => ref
          .read(prefsProvider.notifier)
          .setValue(Prefs.marginPct, (100 - v.round()).clamp(1, 100)),
    );
  }
}

/// What is stored, for the Data section.
final storageUsageProvider =
    FutureProvider.autoDispose<({int sessions, int bytes})>((ref) async {
      final repo = ref.watch(sessionRepositoryProvider);
      return (sessions: await repo.count(), bytes: await repo.storageBytes());
    });

/// Actions of the Data section.
class DataActions extends ConsumerWidget {
  /// Creates the actions.
  const DataActions({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l10n = AppLocalizations.of(context);
    final messenger = ScaffoldMessenger.of(context);
    final repo = ref.watch(sessionRepositoryProvider);
    return Column(
      children: [
        ListTile(
          enableFeedback: false,
          title: Text(l10n.storageUsage),
          subtitle: ref
              .watch(storageUsageProvider)
              .maybeWhen(
                data: (data) => Text(
                  '${l10n.storageSessions(data.sessions)} · '
                  '${(data.bytes / (1024 * 1024)).toStringAsFixed(1)} MB',
                ),
                orElse: () => null,
              ),
        ),
        ListTile(
          enableFeedback: false,
          leading: const Icon(Icons.restore),
          title: Text(l10n.settingResetSettings),
          onTap: () {
            ref.read(prefsProvider.notifier).resetSettings();
            messenger.showSnackBar(
              SnackBar(content: Text(l10n.settingsResetDone)),
            );
          },
        ),
        ListTile(
          enableFeedback: false,
          leading: const Icon(Icons.layers_clear_outlined),
          title: Text(l10n.settingClearUiState),
          onTap: () {
            ref.read(prefsProvider.notifier).clearUiState();
            messenger.showSnackBar(
              SnackBar(content: Text(l10n.settingsClearedDone)),
            );
          },
        ),
        ListTile(
          enableFeedback: false,
          leading: const Icon(Icons.delete_forever_outlined),
          title: Text(l10n.settingDeleteAll),
          subtitle: Text(l10n.settingDeleteAllHelp),
          onTap: () async {
            final ok = await showDialog<bool>(
              context: context,
              builder: (context) => AlertDialog(
                title: Text(l10n.settingDeleteAllConfirm),
                content: Text(l10n.settingDeleteAllHelp),
                actions: [
                  TextButton(
                    onPressed: () => Navigator.pop(context, false),
                    child: Text(l10n.actionCancel),
                  ),
                  FilledButton(
                    onPressed: () => Navigator.pop(context, true),
                    child: Text(l10n.actionConfirmDelete),
                  ),
                ],
              ),
            );
            if (ok ?? false) unawaited(repo.deleteAll());
          },
        ),
      ],
    );
  }
}

/// Every setting, in the order of the sections (plan.md §15.7.6).
List<SettingEntry> buildSettingEntries(AppLocalizations l10n) {
  SettingChoice<String> c(String v, String label) => SettingChoice(v, label);
  final systemOnOff = [
    c('system', l10n.choiceSystem),
    c('on', l10n.choiceOn),
    c('off', l10n.choiceOff),
  ];
  return [
    SettingEntry(
      section: 'training',
      id: 'margin',
      title: l10n.settingMargin,
      help: l10n.settingMarginHelp,
      keywords: const ['margin', 'accuracy', 'tarkkuus', '精度'],
      build: (_) => const AccuracyTile(),
    ),
    SettingEntry(
      section: 'training',
      id: 'cueVolume',
      title: l10n.settingCueVolume,
      help: null,
      keywords: const ['beep', 'volume', 'ääni', '音量'],
      build: (_) => PrefSliderTile(
        prefKey: Prefs.cueVolume,
        title: l10n.settingCueVolume,
        min: 0,
        max: 1,
        divisions: 20,
        label: (v) => l10n.valuePercent((v * 100).round()),
      ),
    ),
    SettingEntry(
      section: 'training',
      id: 'cuePitch',
      title: l10n.settingCuePitch,
      help: null,
      keywords: const ['beep', 'pitch', 'frequency', 'sävel', '高さ'],
      build: (_) => PrefSliderTile(
        prefKey: Prefs.cuePitchHz,
        title: l10n.settingCuePitch,
        min: 400,
        max: 1200,
        divisions: 40,
        label: (v) => l10n.valueHz(v.round()),
      ),
    ),
    SettingEntry(
      section: 'training',
      id: 'minCue',
      title: l10n.settingMinCue,
      help: null,
      keywords: const ['interval', 'beep', 'väli', '間隔'],
      build: (_) => PrefSliderTile(
        prefKey: Prefs.minCueMs,
        title: l10n.settingMinCue,
        min: 100,
        max: 1000,
        divisions: 18,
        label: (v) => l10n.valueMs(v.round()),
      ),
    ),
    SettingEntry(
      section: 'stick',
      id: 'autoReconnect',
      title: l10n.settingAutoReconnect,
      help: l10n.settingAutoReconnectHelp,
      keywords: const ['bluetooth', 'connect', 'yhdistä', '接続'],
      mobileOnly: true,
      build: (_) => PrefSwitchTile(
        prefKey: Prefs.autoReconnect,
        title: l10n.settingAutoReconnect,
        help: l10n.settingAutoReconnectHelp,
      ),
    ),
    SettingEntry(
      section: 'stick',
      id: 'battery',
      title: l10n.settingBattery,
      help: null,
      keywords: const ['battery', 'akku', '電池'],
      mobileOnly: true,
      build: (_) => PrefSliderTile(
        prefKey: Prefs.batteryWarnPct,
        title: l10n.settingBattery,
        min: 5,
        max: 50,
        divisions: 9,
        label: (v) => l10n.valuePercent(v.round()),
      ),
    ),
    SettingEntry(
      section: 'stick',
      id: 'magAssist',
      title: l10n.settingMagAssist,
      help: null,
      keywords: const ['magnetometer', 'compass', 'heading', 'magneetti', '磁気'],
      mobileOnly: true,
      build: (_) => PrefChoiceTile<String>(
        prefKey: Prefs.magAssist,
        title: l10n.settingMagAssist,
        choices: [c('auto', l10n.choiceAuto), c('off', l10n.choiceOff)],
      ),
    ),
    SettingEntry(
      section: 'stick',
      id: 'magSensitivity',
      title: l10n.settingMagSensitivity,
      help: null,
      keywords: const ['disturbance', 'häiriö', '乱れ'],
      mobileOnly: true,
      build: (_) => PrefSliderTile(
        prefKey: Prefs.magSensitivity,
        title: l10n.settingMagSensitivity,
        min: 0,
        max: 1,
        divisions: 10,
        label: (v) => l10n.valuePercent((v * 100).round()),
      ),
    ),
    SettingEntry(
      section: 'stick',
      id: 'autoZero',
      title: l10n.settingAutoZero,
      help: l10n.settingAutoZeroHelp,
      keywords: const ['zero', 'reset', 'nollaus', 'ゼロ'],
      mobileOnly: true,
      build: (_) => PrefSwitchTile(
        prefKey: Prefs.autoSessionZero,
        title: l10n.settingAutoZero,
        help: l10n.settingAutoZeroHelp,
      ),
    ),
    SettingEntry(
      section: 'stick',
      id: 'longPress',
      title: l10n.settingLongPress,
      help: null,
      keywords: const ['button', 'click', 'painike', 'ボタン'],
      mobileOnly: true,
      build: (_) => PrefSliderTile(
        prefKey: Prefs.longPressMs,
        title: l10n.settingLongPress,
        min: 300,
        max: 2000,
        divisions: 17,
        label: (v) => l10n.valueMs(v.round()),
      ),
    ),
    SettingEntry(
      section: 'audio',
      id: 'clipVolume',
      title: l10n.settingClipVolume,
      help: null,
      keywords: const ['warning', 'voice', 'varoitus', '警告'],
      mobileOnly: true,
      build: (_) => PrefSliderTile(
        prefKey: Prefs.clipVolume,
        title: l10n.settingClipVolume,
        min: 0,
        max: 1,
        divisions: 20,
        label: (v) => l10n.valuePercent((v * 100).round()),
      ),
    ),
    SettingEntry(
      section: 'display',
      id: 'theme',
      title: l10n.settingTheme,
      help: null,
      keywords: const ['dark', 'light', 'tumma', 'ダーク'],
      build: (_) => PrefChoiceTile<String>(
        prefKey: Prefs.theme,
        title: l10n.settingTheme,
        choices: [
          c('system', l10n.choiceSystem),
          c('light', l10n.choiceLight),
          c('dark', l10n.choiceDark),
        ],
      ),
    ),
    SettingEntry(
      section: 'display',
      id: 'keepAwake',
      title: l10n.settingKeepAwake,
      help: null,
      keywords: const ['screen', 'wake', 'näyttö', '画面'],
      mobileOnly: true,
      build: (_) => PrefSwitchTile(
        prefKey: Prefs.keepAwake,
        title: l10n.settingKeepAwake,
      ),
    ),
    SettingEntry(
      section: 'display',
      id: 'reduceMotion',
      title: l10n.settingReduceMotion,
      help: null,
      keywords: const ['animation', 'liike', '動き'],
      build: (_) => PrefChoiceTile<String>(
        prefKey: Prefs.reduceMotion,
        title: l10n.settingReduceMotion,
        choices: systemOnOff,
      ),
    ),
    SettingEntry(
      section: 'display',
      id: 'detail3d',
      title: l10n.setting3dDetail,
      help: null,
      keywords: const ['3d', 'quality', 'yksityiskohta', '詳細'],
      build: (_) => PrefChoiceTile<String>(
        prefKey: Prefs.detail3d,
        title: l10n.setting3dDetail,
        choices: [
          c('low', l10n.choiceLow),
          c('medium', l10n.choiceMedium),
          c('high', l10n.choiceHigh),
        ],
      ),
    ),
    SettingEntry(
      section: 'units',
      id: 'unitAngle',
      title: l10n.settingAngles,
      help: null,
      keywords: const ['degrees', 'radians', 'astetta', '度'],
      build: (_) => PrefChoiceTile<String>(
        prefKey: Prefs.unitAngle,
        title: l10n.settingAngles,
        choices: [c('deg', l10n.unitDegrees), c('rad', l10n.unitRadians)],
      ),
    ),
    SettingEntry(
      section: 'units',
      id: 'unitAccel',
      title: l10n.settingAccel,
      help: null,
      keywords: const ['acceleration', 'kiihtyvyys', '加速度'],
      build: (_) => PrefChoiceTile<String>(
        prefKey: Prefs.unitAccel,
        title: l10n.settingAccel,
        choices: [c('mps2', l10n.unitMps2), c('g', l10n.unitG)],
      ),
    ),
    SettingEntry(
      section: 'units',
      id: 'unitRate',
      title: l10n.settingRate,
      help: null,
      keywords: const ['gyroscope', 'rotation', 'kulmanopeus', '角速度'],
      build: (_) => PrefChoiceTile<String>(
        prefKey: Prefs.unitRate,
        title: l10n.settingRate,
        choices: [c('dps', l10n.unitDps), c('radps', l10n.unitRadps)],
      ),
    ),
    SettingEntry(
      section: 'units',
      id: 'unitField',
      title: l10n.settingField,
      help: null,
      keywords: const ['magnetic', 'tesla', 'gauss', 'magneetti', '磁場'],
      build: (_) => PrefChoiceTile<String>(
        prefKey: Prefs.unitField,
        title: l10n.settingField,
        choices: [c('ut', l10n.unitMicrotesla), c('gauss', l10n.unitGauss)],
      ),
    ),
    SettingEntry(
      section: 'charts',
      id: 'tipsMode',
      title: l10n.settingTipsMode,
      help: null,
      keywords: const ['tips', 'combined', 'yhdistetty', '合成'],
      build: (_) => PrefChoiceTile<String>(
        prefKey: Prefs.tipsMode,
        title: l10n.settingTipsMode,
        choices: [
          c('combined', l10n.choiceCombined),
          c('separate', l10n.choiceSeparate),
          c('both', l10n.choiceBoth),
        ],
      ),
    ),
    SettingEntry(
      section: 'charts',
      id: 'chartFrame',
      title: l10n.settingFrame,
      help: null,
      keywords: const ['room', 'body', 'huone', '座標'],
      build: (_) => PrefChoiceTile<String>(
        prefKey: Prefs.chartFrame,
        title: l10n.settingFrame,
        choices: [c('room', l10n.choiceRoom), c('body', l10n.choiceBody)],
      ),
    ),
    SettingEntry(
      section: 'language',
      id: 'language',
      title: l10n.settingLanguage,
      help: null,
      keywords: const ['english', 'suomi', '日本語', 'finnish', 'japanese'],
      build: (_) => PrefChoiceTile<String>(
        prefKey: Prefs.language,
        title: l10n.settingLanguage,
        choices: [
          c('system', l10n.choiceSystem),
          c('en', l10n.choiceEnglish),
          c('fi', l10n.choiceFinnish),
          c('ja', l10n.choiceJapanese),
        ],
      ),
    ),
    SettingEntry(
      section: 'data',
      id: 'exportFormat',
      title: l10n.settingExportFormat,
      help: null,
      keywords: const ['zip', 'csv', 'export', 'vienti', '書き出し'],
      build: (_) => PrefChoiceTile<String>(
        prefKey: Prefs.exportFormat,
        title: l10n.settingExportFormat,
        choices: [c('zip', l10n.choiceZip), c('csv', l10n.choiceCsv)],
      ),
    ),
    SettingEntry(
      section: 'data',
      id: 'dataActions',
      title: l10n.settingResetSettings,
      help: l10n.settingDeleteAllHelp,
      keywords: [
        l10n.settingClearUiState,
        l10n.settingDeleteAll,
        l10n.storageUsage,
        'storage',
        'reset',
        'delete',
      ],
      build: (_) => const DataActions(),
    ),
  ];
}

/// The entries that exist on this platform.
List<SettingEntry> platformSettingEntries(AppLocalizations l10n, {bool? web}) =>
    [
      for (final e in buildSettingEntries(l10n))
        if (!(e.mobileOnly && (web ?? kIsWeb))) e,
    ];
