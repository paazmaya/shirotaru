/// Every path of the app (plan.md §15.3). URLs hold only ids and view
/// parameters, never file paths, row numbers or data.
abstract final class AppRoutes {
  /// Redirects to the last route, the first-run flow or the home destination.
  static const root = '/';

  /// First run.
  static const welcome = '/welcome';

  /// Live view (mobile only).
  static const live = '/live';

  /// Drill preset list (mobile only).
  static const drills = '/drills';

  /// Session list.
  static const sessions = '/sessions';

  /// Import CSV or ZIP.
  static const sessionsImport = '/sessions/import';

  /// Chart workspace.
  static const charts = '/charts';

  /// Stick panel (mobile only).
  static const stick = '/stick';

  /// Zero reset (mobile only).
  static const stickZero = '/stick/zero';

  /// Floor-zero wizard (mobile only).
  static const stickFloorZero = '/stick/floor-zero';

  /// Magnetic calibration wizard (mobile only).
  static const stickMagCal = '/stick/mag-cal';

  /// Diagnostics (mobile only).
  static const stickDiagnostics = '/stick/diagnostics';

  /// Settings.
  static const settings = '/settings';

  /// About.
  static const about = '/about';

  /// Licences.
  static const licenses = '/about/licenses';

  /// Help and glossary.
  static const help = '/help';

  /// `/sessions/<id>`.
  static String session(String id) => '/sessions/$id';

  /// `/sessions/<id>/<tab>`.
  static String sessionTab(String id, String tab) => '/sessions/$id/$tab';

  /// `/drills/<id>`.
  static String drill(String id) => '/drills/$id';

  /// `/charts/presets/<id>`.
  static String chartPreset(String id) => '/charts/presets/$id';

  /// `/settings/<section>`.
  static String settingsSection(String section) => '/settings/$section';

  /// `/help/<topic>`.
  static String helpTopic(String topic) => '/help/$topic';

  /// Whether a path needs the stick and therefore does not exist in the
  /// browser (the "Web" column of plan.md §15.3).
  static bool isMobileOnly(String path) =>
      path == live ||
      path == drills ||
      path.startsWith('$drills/') ||
      path == stick ||
      path.startsWith('$stick/');
}

/// The tabs of a session, in the order of its URL segments.
const sessionTabs = ['replay', 'chart', 'timing', 'lineage'];

/// The sections of Settings, in order.
const settingsSections = [
  'training',
  'stick',
  'audio',
  'display',
  'units',
  'charts',
  'language',
  'data',
];
