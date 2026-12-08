import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:shirotaru_ui/shirotaru_ui.dart';

import '../../core/l10n/generated/app_localizations.dart';
import '../../core/platform.dart';
import '../../core/router/routes.dart';
import '../../widgets/screen_scaffold.dart';
import 'settings_registry.dart';

/// The name of a settings section.
String sectionLabel(AppLocalizations l10n, String section) => switch (section) {
  'training' => l10n.sectionTraining,
  'stick' => l10n.sectionStick,
  'audio' => l10n.sectionAudio,
  'display' => l10n.sectionDisplay,
  'units' => l10n.sectionUnits,
  'charts' => l10n.sectionCharts,
  'language' => l10n.sectionLanguage,
  _ => l10n.sectionData,
};

IconData _sectionIcon(String section) => switch (section) {
  'training' => Icons.gps_fixed,
  'stick' => Icons.straighten,
  'audio' => Icons.volume_up_outlined,
  'display' => Icons.palette_outlined,
  'units' => Icons.square_foot,
  'charts' => Icons.show_chart,
  'language' => Icons.language,
  _ => Icons.storage_outlined,
};

/// `/settings`, `/settings/:section` and the search (`q`).
class SettingsScreen extends ConsumerWidget {
  /// Creates the screen. An unknown [section] is ignored, as unknown
  /// parameters are everywhere (plan.md §15.3).
  const SettingsScreen({super.key, this.section, this.query = ''});

  /// Section to show, or `null` for the overview.
  final String? section;

  /// Search text.
  final String query;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l10n = AppLocalizations.of(context);
    final isWeb = ref.watch(isWebProvider);
    final entries = platformSettingEntries(l10n, web: isWeb);
    final sections = [
      for (final s in settingsSections)
        if (entries.any((e) => e.section == s)) s,
    ];
    final current = sections.contains(section) ? section : null;
    final searching = query.trim().isNotEmpty;

    final Widget body;
    if (searching) {
      final hits = entries.where((e) => e.matches(query)).toList();
      body = hits.isEmpty
          ? EmptyState(icon: Icons.search_off, title: l10n.settingsNoMatch)
          : ListView(
              children: [
                for (final e in hits) ...[
                  Padding(
                    padding: const EdgeInsets.fromLTRB(16, 12, 16, 0),
                    child: Text(
                      sectionLabel(l10n, e.section),
                      style: Theme.of(context).textTheme.labelMedium,
                    ),
                  ),
                  e.build(context),
                ],
              ],
            );
    } else if (current != null) {
      body = ListView(
        children: [
          for (final e in entries.where((e) => e.section == current))
            e.build(context),
        ],
      );
    } else {
      body = ListView(
        children: [
          for (final s in sections)
            NavSettingTile(
              icon: _sectionIcon(s),
              title: sectionLabel(l10n, s),
              onTap: () => context.go(AppRoutes.settingsSection(s)),
            ),
          const Divider(),
          if (!isWeb)
            NavSettingTile(
              icon: Icons.tune,
              title: l10n.drillsTitle,
              onTap: () => context.go(AppRoutes.drills),
            ),
          NavSettingTile(
            icon: Icons.help_outline,
            title: l10n.helpTitle,
            onTap: () => context.go(AppRoutes.help),
          ),
          NavSettingTile(
            icon: Icons.info_outline,
            title: l10n.aboutTitle,
            onTap: () => context.go(AppRoutes.about),
          ),
        ],
      );
    }

    final title = current == null
        ? l10n.settingsTitle
        : sectionLabel(l10n, current);
    return ScreenScaffold(
      title: title,
      readingWidth: true,
      body: Column(
        children: [
          Padding(
            padding: const EdgeInsets.fromLTRB(16, 8, 16, 8),
            child: _SearchField(query: query, section: current),
          ),
          Expanded(child: body),
        ],
      ),
    );
  }
}

class _SearchField extends StatefulWidget {
  const _SearchField({required this.query, required this.section});

  final String query;
  final String? section;

  @override
  State<_SearchField> createState() => _SearchFieldState();
}

class _SearchFieldState extends State<_SearchField> {
  late final TextEditingController _controller = TextEditingController(
    text: widget.query,
  );

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    return TextField(
      controller: _controller,
      textInputAction: TextInputAction.search,
      decoration: InputDecoration(
        prefixIcon: const Icon(Icons.search),
        hintText: l10n.settingsSearchHint,
        isDense: true,
      ),
      onChanged: (v) {
        final base = widget.section == null
            ? AppRoutes.settings
            : AppRoutes.settingsSection(widget.section!);
        context.go(
          Uri(
            path: base,
            queryParameters: v.trim().isEmpty ? null : {'q': v.trim()},
          ).toString(),
        );
      },
    );
  }
}
