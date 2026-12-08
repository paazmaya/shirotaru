import 'dart:async';

import 'package:flutter/foundation.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_localizations/flutter_localizations.dart';
import 'package:intl/intl.dart' as intl;

import 'app_localizations_en.dart';
import 'app_localizations_fi.dart';
import 'app_localizations_ja.dart';

// ignore_for_file: type=lint

/// Callers can lookup localized strings with an instance of AppLocalizations
/// returned by `AppLocalizations.of(context)`.
///
/// Applications need to include `AppLocalizations.delegate()` in their app's
/// `localizationDelegates` list, and the locales they support in the app's
/// `supportedLocales` list. For example:
///
/// ```dart
/// import 'generated/app_localizations.dart';
///
/// return MaterialApp(
///   localizationsDelegates: AppLocalizations.localizationsDelegates,
///   supportedLocales: AppLocalizations.supportedLocales,
///   home: MyApplicationHome(),
/// );
/// ```
///
/// ## Update pubspec.yaml
///
/// Please make sure to update your pubspec.yaml to include the following
/// packages:
///
/// ```yaml
/// dependencies:
///   # Internationalization support.
///   flutter_localizations:
///     sdk: flutter
///   intl: any # Use the pinned version from flutter_localizations
///
///   # Rest of dependencies
/// ```
///
/// ## iOS Applications
///
/// iOS applications define key application metadata, including supported
/// locales, in an Info.plist file that is built into the application bundle.
/// To configure the locales supported by your app, you’ll need to edit this
/// file.
///
/// First, open your project’s ios/Runner.xcworkspace Xcode workspace file.
/// Then, in the Project Navigator, open the Info.plist file under the Runner
/// project’s Runner folder.
///
/// Next, select the Information Property List item, select Add Item from the
/// Editor menu, then select Localizations from the pop-up menu.
///
/// Select and expand the newly-created Localizations item then, for each
/// locale your application supports, add a new item and select the locale
/// you wish to add from the pop-up menu in the Value field. This list should
/// be consistent with the languages listed in the AppLocalizations.supportedLocales
/// property.
abstract class AppLocalizations {
  AppLocalizations(String locale)
    : localeName = intl.Intl.canonicalizedLocale(locale.toString());

  final String localeName;

  static AppLocalizations of(BuildContext context) {
    return Localizations.of<AppLocalizations>(context, AppLocalizations)!;
  }

  static const LocalizationsDelegate<AppLocalizations> delegate =
      _AppLocalizationsDelegate();

  /// A list of this localizations delegate along with the default localizations
  /// delegates.
  ///
  /// Returns a list of localizations delegates containing this delegate along with
  /// GlobalMaterialLocalizations.delegate, GlobalCupertinoLocalizations.delegate,
  /// and GlobalWidgetsLocalizations.delegate.
  ///
  /// Additional delegates can be added by appending to this list in
  /// MaterialApp. This list does not have to be used at all if a custom list
  /// of delegates is preferred or required.
  static const List<LocalizationsDelegate<dynamic>> localizationsDelegates =
      <LocalizationsDelegate<dynamic>>[
        delegate,
        GlobalMaterialLocalizations.delegate,
        GlobalCupertinoLocalizations.delegate,
        GlobalWidgetsLocalizations.delegate,
      ];

  /// A list of this localizations delegate's supported locales.
  static const List<Locale> supportedLocales = <Locale>[
    Locale('en'),
    Locale('fi'),
    Locale('ja'),
  ];

  /// No description provided for @appTitle.
  ///
  /// In en, this message translates to:
  /// **'Shirotaru'**
  String get appTitle;

  /// No description provided for @navLive.
  ///
  /// In en, this message translates to:
  /// **'Live'**
  String get navLive;

  /// No description provided for @navSessions.
  ///
  /// In en, this message translates to:
  /// **'Sessions'**
  String get navSessions;

  /// No description provided for @navCharts.
  ///
  /// In en, this message translates to:
  /// **'Charts'**
  String get navCharts;

  /// No description provided for @navStick.
  ///
  /// In en, this message translates to:
  /// **'Stick'**
  String get navStick;

  /// No description provided for @navSettings.
  ///
  /// In en, this message translates to:
  /// **'Settings'**
  String get navSettings;

  /// No description provided for @endRedName.
  ///
  /// In en, this message translates to:
  /// **'Red end'**
  String get endRedName;

  /// No description provided for @endBlueName.
  ///
  /// In en, this message translates to:
  /// **'Blue end'**
  String get endBlueName;

  /// No description provided for @endRedLetter.
  ///
  /// In en, this message translates to:
  /// **'R'**
  String get endRedLetter;

  /// No description provided for @endBlueLetter.
  ///
  /// In en, this message translates to:
  /// **'B'**
  String get endBlueLetter;

  /// No description provided for @statusConnected.
  ///
  /// In en, this message translates to:
  /// **'Stick connected'**
  String get statusConnected;

  /// No description provided for @actionStop.
  ///
  /// In en, this message translates to:
  /// **'Stop'**
  String get actionStop;

  /// No description provided for @statusNotConnected.
  ///
  /// In en, this message translates to:
  /// **'Stick not connected'**
  String get statusNotConnected;

  /// No description provided for @actionCopyLink.
  ///
  /// In en, this message translates to:
  /// **'Copy link'**
  String get actionCopyLink;

  /// No description provided for @linkCopied.
  ///
  /// In en, this message translates to:
  /// **'Link copied'**
  String get linkCopied;

  /// No description provided for @actionDelete.
  ///
  /// In en, this message translates to:
  /// **'Delete'**
  String get actionDelete;

  /// No description provided for @actionExport.
  ///
  /// In en, this message translates to:
  /// **'Export'**
  String get actionExport;

  /// No description provided for @actionImport.
  ///
  /// In en, this message translates to:
  /// **'Import'**
  String get actionImport;

  /// No description provided for @actionCancel.
  ///
  /// In en, this message translates to:
  /// **'Cancel'**
  String get actionCancel;

  /// No description provided for @actionUndo.
  ///
  /// In en, this message translates to:
  /// **'Undo'**
  String get actionUndo;

  /// No description provided for @actionBack.
  ///
  /// In en, this message translates to:
  /// **'Back'**
  String get actionBack;

  /// No description provided for @actionNext.
  ///
  /// In en, this message translates to:
  /// **'Next'**
  String get actionNext;

  /// No description provided for @actionSkip.
  ///
  /// In en, this message translates to:
  /// **'Skip'**
  String get actionSkip;

  /// No description provided for @actionDone.
  ///
  /// In en, this message translates to:
  /// **'Done'**
  String get actionDone;

  /// No description provided for @actionClear.
  ///
  /// In en, this message translates to:
  /// **'Clear'**
  String get actionClear;

  /// No description provided for @actionRetry.
  ///
  /// In en, this message translates to:
  /// **'Try again'**
  String get actionRetry;

  /// No description provided for @actionConfirmDelete.
  ///
  /// In en, this message translates to:
  /// **'Delete everything'**
  String get actionConfirmDelete;

  /// No description provided for @loading.
  ///
  /// In en, this message translates to:
  /// **'Loading…'**
  String get loading;

  /// No description provided for @errorGenericTitle.
  ///
  /// In en, this message translates to:
  /// **'Something went wrong'**
  String get errorGenericTitle;

  /// No description provided for @errorGenericMessage.
  ///
  /// In en, this message translates to:
  /// **'Try again. If it keeps happening, copy the diagnostics from the Stick panel.'**
  String get errorGenericMessage;

  /// No description provided for @notFoundTitle.
  ///
  /// In en, this message translates to:
  /// **'Page not found'**
  String get notFoundTitle;

  /// No description provided for @notFoundMessage.
  ///
  /// In en, this message translates to:
  /// **'This address does not lead anywhere in Shirotaru.'**
  String get notFoundMessage;

  /// No description provided for @notFoundAction.
  ///
  /// In en, this message translates to:
  /// **'Go to the start'**
  String get notFoundAction;

  /// No description provided for @notOnDeviceTitle.
  ///
  /// In en, this message translates to:
  /// **'Not on this device'**
  String get notOnDeviceTitle;

  /// No description provided for @notOnDeviceMessage.
  ///
  /// In en, this message translates to:
  /// **'This session is not stored here. Import its file to open it.'**
  String get notOnDeviceMessage;

  /// No description provided for @notOnWebTitle.
  ///
  /// In en, this message translates to:
  /// **'Not available in the browser'**
  String get notOnWebTitle;

  /// No description provided for @notOnWebMessage.
  ///
  /// In en, this message translates to:
  /// **'Live practice and the stick panel need the phone app. The browser version views and compares recorded sessions.'**
  String get notOnWebMessage;

  /// No description provided for @comingNextTitle.
  ///
  /// In en, this message translates to:
  /// **'Coming next'**
  String get comingNextTitle;

  /// No description provided for @comingNextMessage.
  ///
  /// In en, this message translates to:
  /// **'This view is not built yet, but its address already works and is remembered.'**
  String get comingNextMessage;

  /// No description provided for @liveTitle.
  ///
  /// In en, this message translates to:
  /// **'Live'**
  String get liveTitle;

  /// No description provided for @drillsTitle.
  ///
  /// In en, this message translates to:
  /// **'Drill presets'**
  String get drillsTitle;

  /// No description provided for @chartsTitle.
  ///
  /// In en, this message translates to:
  /// **'Charts'**
  String get chartsTitle;

  /// No description provided for @stickTitle.
  ///
  /// In en, this message translates to:
  /// **'Stick'**
  String get stickTitle;

  /// No description provided for @zeroTitle.
  ///
  /// In en, this message translates to:
  /// **'Zero reset'**
  String get zeroTitle;

  /// No description provided for @floorZeroTitle.
  ///
  /// In en, this message translates to:
  /// **'Floor-zero calibration'**
  String get floorZeroTitle;

  /// No description provided for @magCalTitle.
  ///
  /// In en, this message translates to:
  /// **'Magnetic calibration'**
  String get magCalTitle;

  /// No description provided for @diagnosticsTitle.
  ///
  /// In en, this message translates to:
  /// **'Diagnostics'**
  String get diagnosticsTitle;

  /// No description provided for @importTitle.
  ///
  /// In en, this message translates to:
  /// **'Import sessions'**
  String get importTitle;

  /// No description provided for @sessionsTitle.
  ///
  /// In en, this message translates to:
  /// **'Sessions'**
  String get sessionsTitle;

  /// No description provided for @sessionsEmptyMobileTitle.
  ///
  /// In en, this message translates to:
  /// **'Record your first session'**
  String get sessionsEmptyMobileTitle;

  /// No description provided for @sessionsEmptyMobileMessage.
  ///
  /// In en, this message translates to:
  /// **'Connect the stick and record. Sessions are stored only on this device.'**
  String get sessionsEmptyMobileMessage;

  /// No description provided for @sessionsEmptyMobileAction.
  ///
  /// In en, this message translates to:
  /// **'Go to Live'**
  String get sessionsEmptyMobileAction;

  /// No description provided for @sessionsEmptyWebTitle.
  ///
  /// In en, this message translates to:
  /// **'Import a CSV or ZIP'**
  String get sessionsEmptyWebTitle;

  /// No description provided for @sessionsEmptyWebMessage.
  ///
  /// In en, this message translates to:
  /// **'Imported sessions stay in this browser and never leave it.'**
  String get sessionsEmptyWebMessage;

  /// No description provided for @sessionsEmptyFilteredTitle.
  ///
  /// In en, this message translates to:
  /// **'No session matches'**
  String get sessionsEmptyFilteredTitle;

  /// No description provided for @sessionsEmptyFilteredMessage.
  ///
  /// In en, this message translates to:
  /// **'Change or clear the filters.'**
  String get sessionsEmptyFilteredMessage;

  /// No description provided for @sessionsClearFilters.
  ///
  /// In en, this message translates to:
  /// **'Clear filters'**
  String get sessionsClearFilters;

  /// No description provided for @sessionsSelected.
  ///
  /// In en, this message translates to:
  /// **'{count} selected'**
  String sessionsSelected(int count);

  /// No description provided for @actionCompare.
  ///
  /// In en, this message translates to:
  /// **'Compare in charts'**
  String get actionCompare;

  /// No description provided for @filterSearchHint.
  ///
  /// In en, this message translates to:
  /// **'Search name or notes'**
  String get filterSearchHint;

  /// No description provided for @filterHasGaps.
  ///
  /// In en, this message translates to:
  /// **'Has gaps'**
  String get filterHasGaps;

  /// No description provided for @sortNewest.
  ///
  /// In en, this message translates to:
  /// **'Newest first'**
  String get sortNewest;

  /// No description provided for @sortOldest.
  ///
  /// In en, this message translates to:
  /// **'Oldest first'**
  String get sortOldest;

  /// No description provided for @sortLongest.
  ///
  /// In en, this message translates to:
  /// **'Longest first'**
  String get sortLongest;

  /// No description provided for @groupDay.
  ///
  /// In en, this message translates to:
  /// **'By day'**
  String get groupDay;

  /// No description provided for @groupWeek.
  ///
  /// In en, this message translates to:
  /// **'By week'**
  String get groupWeek;

  /// No description provided for @groupNone.
  ///
  /// In en, this message translates to:
  /// **'No grouping'**
  String get groupNone;

  /// No description provided for @modeFree.
  ///
  /// In en, this message translates to:
  /// **'Free'**
  String get modeFree;

  /// No description provided for @modeDrill.
  ///
  /// In en, this message translates to:
  /// **'Thrust drill'**
  String get modeDrill;

  /// No description provided for @modeFollow.
  ///
  /// In en, this message translates to:
  /// **'Follow a path'**
  String get modeFollow;

  /// No description provided for @weekOf.
  ///
  /// In en, this message translates to:
  /// **'Week of {date}'**
  String weekOf(String date);

  /// No description provided for @sessionUnnamed.
  ///
  /// In en, this message translates to:
  /// **'Untitled session'**
  String get sessionUnnamed;

  /// No description provided for @sessionFlagGaps.
  ///
  /// In en, this message translates to:
  /// **'Gaps'**
  String get sessionFlagGaps;

  /// No description provided for @sessionFlagInterrupted.
  ///
  /// In en, this message translates to:
  /// **'Interrupted'**
  String get sessionFlagInterrupted;

  /// No description provided for @sessionFlagImported.
  ///
  /// In en, this message translates to:
  /// **'Imported'**
  String get sessionFlagImported;

  /// No description provided for @sessionDeleted.
  ///
  /// In en, this message translates to:
  /// **'Session deleted'**
  String get sessionDeleted;

  /// No description provided for @tabOverview.
  ///
  /// In en, this message translates to:
  /// **'Overview'**
  String get tabOverview;

  /// No description provided for @tabReplay.
  ///
  /// In en, this message translates to:
  /// **'Replay'**
  String get tabReplay;

  /// No description provided for @tabChart.
  ///
  /// In en, this message translates to:
  /// **'Chart'**
  String get tabChart;

  /// No description provided for @tabTiming.
  ///
  /// In en, this message translates to:
  /// **'Timing'**
  String get tabTiming;

  /// No description provided for @tabLineage.
  ///
  /// In en, this message translates to:
  /// **'Lineage'**
  String get tabLineage;

  /// No description provided for @detailName.
  ///
  /// In en, this message translates to:
  /// **'Name'**
  String get detailName;

  /// No description provided for @detailNotes.
  ///
  /// In en, this message translates to:
  /// **'Notes'**
  String get detailNotes;

  /// No description provided for @detailDate.
  ///
  /// In en, this message translates to:
  /// **'Date'**
  String get detailDate;

  /// No description provided for @detailDuration.
  ///
  /// In en, this message translates to:
  /// **'Duration'**
  String get detailDuration;

  /// No description provided for @detailMode.
  ///
  /// In en, this message translates to:
  /// **'Mode'**
  String get detailMode;

  /// No description provided for @detailAccuracy.
  ///
  /// In en, this message translates to:
  /// **'Accuracy'**
  String get detailAccuracy;

  /// No description provided for @detailNoScore.
  ///
  /// In en, this message translates to:
  /// **'No score yet'**
  String get detailNoScore;

  /// No description provided for @detailFirmware.
  ///
  /// In en, this message translates to:
  /// **'Firmware'**
  String get detailFirmware;

  /// No description provided for @detailReferenceMissing.
  ///
  /// In en, this message translates to:
  /// **'Reference not on this device'**
  String get detailReferenceMissing;

  /// No description provided for @detailApproximate.
  ///
  /// In en, this message translates to:
  /// **'Imported without metadata: replay is approximate.'**
  String get detailApproximate;

  /// No description provided for @settingsTitle.
  ///
  /// In en, this message translates to:
  /// **'Settings'**
  String get settingsTitle;

  /// No description provided for @settingsSearchHint.
  ///
  /// In en, this message translates to:
  /// **'Search settings'**
  String get settingsSearchHint;

  /// No description provided for @settingsNoMatch.
  ///
  /// In en, this message translates to:
  /// **'No setting matches'**
  String get settingsNoMatch;

  /// No description provided for @sectionTraining.
  ///
  /// In en, this message translates to:
  /// **'Training'**
  String get sectionTraining;

  /// No description provided for @sectionStick.
  ///
  /// In en, this message translates to:
  /// **'Stick'**
  String get sectionStick;

  /// No description provided for @sectionAudio.
  ///
  /// In en, this message translates to:
  /// **'Audio'**
  String get sectionAudio;

  /// No description provided for @sectionDisplay.
  ///
  /// In en, this message translates to:
  /// **'Display'**
  String get sectionDisplay;

  /// No description provided for @sectionUnits.
  ///
  /// In en, this message translates to:
  /// **'Units'**
  String get sectionUnits;

  /// No description provided for @sectionCharts.
  ///
  /// In en, this message translates to:
  /// **'Charts'**
  String get sectionCharts;

  /// No description provided for @sectionLanguage.
  ///
  /// In en, this message translates to:
  /// **'Language'**
  String get sectionLanguage;

  /// No description provided for @sectionData.
  ///
  /// In en, this message translates to:
  /// **'Data'**
  String get sectionData;

  /// No description provided for @settingMargin.
  ///
  /// In en, this message translates to:
  /// **'Default accuracy'**
  String get settingMargin;

  /// No description provided for @settingMarginHelp.
  ///
  /// In en, this message translates to:
  /// **'Lower the error margin as you improve.'**
  String get settingMarginHelp;

  /// No description provided for @accuracyValue.
  ///
  /// In en, this message translates to:
  /// **'{percent} % (±{degrees}°)'**
  String accuracyValue(int percent, String degrees);

  /// No description provided for @settingCueVolume.
  ///
  /// In en, this message translates to:
  /// **'Cue volume'**
  String get settingCueVolume;

  /// No description provided for @settingCuePitch.
  ///
  /// In en, this message translates to:
  /// **'Cue pitch'**
  String get settingCuePitch;

  /// No description provided for @settingMinCue.
  ///
  /// In en, this message translates to:
  /// **'Shortest cue interval'**
  String get settingMinCue;

  /// No description provided for @settingAutoReconnect.
  ///
  /// In en, this message translates to:
  /// **'Reconnect automatically'**
  String get settingAutoReconnect;

  /// No description provided for @settingAutoReconnectHelp.
  ///
  /// In en, this message translates to:
  /// **'Reconnects to the remembered stick. It never resumes a recording by itself.'**
  String get settingAutoReconnectHelp;

  /// No description provided for @settingBattery.
  ///
  /// In en, this message translates to:
  /// **'Battery warning level'**
  String get settingBattery;

  /// No description provided for @settingMagAssist.
  ///
  /// In en, this message translates to:
  /// **'Magnetometer assist'**
  String get settingMagAssist;

  /// No description provided for @settingMagSensitivity.
  ///
  /// In en, this message translates to:
  /// **'Magnetic disturbance sensitivity'**
  String get settingMagSensitivity;

  /// No description provided for @settingAutoZero.
  ///
  /// In en, this message translates to:
  /// **'Auto session-zero'**
  String get settingAutoZero;

  /// No description provided for @settingAutoZeroHelp.
  ///
  /// In en, this message translates to:
  /// **'Zero after about 2 seconds of stillness instead of waiting for a click.'**
  String get settingAutoZeroHelp;

  /// No description provided for @settingLongPress.
  ///
  /// In en, this message translates to:
  /// **'Long-press threshold'**
  String get settingLongPress;

  /// No description provided for @settingClipVolume.
  ///
  /// In en, this message translates to:
  /// **'Warning clip volume'**
  String get settingClipVolume;

  /// No description provided for @settingTheme.
  ///
  /// In en, this message translates to:
  /// **'Theme'**
  String get settingTheme;

  /// No description provided for @settingKeepAwake.
  ///
  /// In en, this message translates to:
  /// **'Keep screen on in Live'**
  String get settingKeepAwake;

  /// No description provided for @settingReduceMotion.
  ///
  /// In en, this message translates to:
  /// **'Reduce motion'**
  String get settingReduceMotion;

  /// No description provided for @setting3dDetail.
  ///
  /// In en, this message translates to:
  /// **'3D detail'**
  String get setting3dDetail;

  /// No description provided for @settingAngles.
  ///
  /// In en, this message translates to:
  /// **'Angles'**
  String get settingAngles;

  /// No description provided for @settingAccel.
  ///
  /// In en, this message translates to:
  /// **'Acceleration'**
  String get settingAccel;

  /// No description provided for @settingRate.
  ///
  /// In en, this message translates to:
  /// **'Angular rate'**
  String get settingRate;

  /// No description provided for @settingField.
  ///
  /// In en, this message translates to:
  /// **'Magnetic field'**
  String get settingField;

  /// No description provided for @settingTipsMode.
  ///
  /// In en, this message translates to:
  /// **'Default tips mode'**
  String get settingTipsMode;

  /// No description provided for @settingFrame.
  ///
  /// In en, this message translates to:
  /// **'Default frame for combined values'**
  String get settingFrame;

  /// No description provided for @settingLanguage.
  ///
  /// In en, this message translates to:
  /// **'App and clip language'**
  String get settingLanguage;

  /// No description provided for @settingExportFormat.
  ///
  /// In en, this message translates to:
  /// **'Default export format'**
  String get settingExportFormat;

  /// No description provided for @settingResetSettings.
  ///
  /// In en, this message translates to:
  /// **'Reset settings to defaults'**
  String get settingResetSettings;

  /// No description provided for @settingClearUiState.
  ///
  /// In en, this message translates to:
  /// **'Clear remembered screens and filters'**
  String get settingClearUiState;

  /// No description provided for @settingDeleteAll.
  ///
  /// In en, this message translates to:
  /// **'Delete all data'**
  String get settingDeleteAll;

  /// No description provided for @settingDeleteAllHelp.
  ///
  /// In en, this message translates to:
  /// **'Removes every session and preset from this device. This cannot be undone.'**
  String get settingDeleteAllHelp;

  /// No description provided for @settingDeleteAllConfirm.
  ///
  /// In en, this message translates to:
  /// **'Delete all sessions and presets?'**
  String get settingDeleteAllConfirm;

  /// No description provided for @settingsResetDone.
  ///
  /// In en, this message translates to:
  /// **'Settings reset'**
  String get settingsResetDone;

  /// No description provided for @settingsClearedDone.
  ///
  /// In en, this message translates to:
  /// **'Remembered screens cleared'**
  String get settingsClearedDone;

  /// No description provided for @storageUsage.
  ///
  /// In en, this message translates to:
  /// **'Storage used'**
  String get storageUsage;

  /// No description provided for @storageSessions.
  ///
  /// In en, this message translates to:
  /// **'{count} sessions'**
  String storageSessions(int count);

  /// No description provided for @choiceSystem.
  ///
  /// In en, this message translates to:
  /// **'System'**
  String get choiceSystem;

  /// No description provided for @choiceOn.
  ///
  /// In en, this message translates to:
  /// **'On'**
  String get choiceOn;

  /// No description provided for @choiceOff.
  ///
  /// In en, this message translates to:
  /// **'Off'**
  String get choiceOff;

  /// No description provided for @choiceAuto.
  ///
  /// In en, this message translates to:
  /// **'Auto'**
  String get choiceAuto;

  /// No description provided for @choiceLight.
  ///
  /// In en, this message translates to:
  /// **'Light'**
  String get choiceLight;

  /// No description provided for @choiceDark.
  ///
  /// In en, this message translates to:
  /// **'Dark'**
  String get choiceDark;

  /// No description provided for @choiceLow.
  ///
  /// In en, this message translates to:
  /// **'Low'**
  String get choiceLow;

  /// No description provided for @choiceMedium.
  ///
  /// In en, this message translates to:
  /// **'Medium'**
  String get choiceMedium;

  /// No description provided for @choiceHigh.
  ///
  /// In en, this message translates to:
  /// **'High'**
  String get choiceHigh;

  /// No description provided for @choiceCombined.
  ///
  /// In en, this message translates to:
  /// **'Combined'**
  String get choiceCombined;

  /// No description provided for @choiceSeparate.
  ///
  /// In en, this message translates to:
  /// **'Separate'**
  String get choiceSeparate;

  /// No description provided for @choiceBoth.
  ///
  /// In en, this message translates to:
  /// **'Both'**
  String get choiceBoth;

  /// No description provided for @choiceRoom.
  ///
  /// In en, this message translates to:
  /// **'Room'**
  String get choiceRoom;

  /// No description provided for @choiceBody.
  ///
  /// In en, this message translates to:
  /// **'Body'**
  String get choiceBody;

  /// No description provided for @choiceZip.
  ///
  /// In en, this message translates to:
  /// **'ZIP with metadata'**
  String get choiceZip;

  /// No description provided for @choiceCsv.
  ///
  /// In en, this message translates to:
  /// **'Plain CSV'**
  String get choiceCsv;

  /// No description provided for @choiceEnglish.
  ///
  /// In en, this message translates to:
  /// **'English'**
  String get choiceEnglish;

  /// No description provided for @choiceFinnish.
  ///
  /// In en, this message translates to:
  /// **'Suomi'**
  String get choiceFinnish;

  /// No description provided for @choiceJapanese.
  ///
  /// In en, this message translates to:
  /// **'日本語'**
  String get choiceJapanese;

  /// No description provided for @unitDegrees.
  ///
  /// In en, this message translates to:
  /// **'° (degrees)'**
  String get unitDegrees;

  /// No description provided for @unitRadians.
  ///
  /// In en, this message translates to:
  /// **'rad'**
  String get unitRadians;

  /// No description provided for @unitMps2.
  ///
  /// In en, this message translates to:
  /// **'m/s²'**
  String get unitMps2;

  /// No description provided for @unitG.
  ///
  /// In en, this message translates to:
  /// **'g'**
  String get unitG;

  /// No description provided for @unitDps.
  ///
  /// In en, this message translates to:
  /// **'°/s'**
  String get unitDps;

  /// No description provided for @unitRadps.
  ///
  /// In en, this message translates to:
  /// **'rad/s'**
  String get unitRadps;

  /// No description provided for @unitMicrotesla.
  ///
  /// In en, this message translates to:
  /// **'µT'**
  String get unitMicrotesla;

  /// No description provided for @unitGauss.
  ///
  /// In en, this message translates to:
  /// **'gauss'**
  String get unitGauss;

  /// No description provided for @valuePercent.
  ///
  /// In en, this message translates to:
  /// **'{value} %'**
  String valuePercent(int value);

  /// No description provided for @valueMs.
  ///
  /// In en, this message translates to:
  /// **'{value} ms'**
  String valueMs(int value);

  /// No description provided for @valueHz.
  ///
  /// In en, this message translates to:
  /// **'{value} Hz'**
  String valueHz(int value);

  /// No description provided for @aboutTitle.
  ///
  /// In en, this message translates to:
  /// **'About'**
  String get aboutTitle;

  /// No description provided for @aboutAppVersion.
  ///
  /// In en, this message translates to:
  /// **'App version'**
  String get aboutAppVersion;

  /// No description provided for @aboutCoreVersion.
  ///
  /// In en, this message translates to:
  /// **'Rust core'**
  String get aboutCoreVersion;

  /// No description provided for @aboutProtocol.
  ///
  /// In en, this message translates to:
  /// **'Wire protocol'**
  String get aboutProtocol;

  /// No description provided for @aboutCoreUnavailable.
  ///
  /// In en, this message translates to:
  /// **'Not loaded'**
  String get aboutCoreUnavailable;

  /// No description provided for @aboutStorageDevice.
  ///
  /// In en, this message translates to:
  /// **'Your sessions are stored only on this device.'**
  String get aboutStorageDevice;

  /// No description provided for @aboutStorageBrowser.
  ///
  /// In en, this message translates to:
  /// **'Your sessions are stored only in this browser.'**
  String get aboutStorageBrowser;

  /// No description provided for @aboutLicenses.
  ///
  /// In en, this message translates to:
  /// **'Licences'**
  String get aboutLicenses;

  /// No description provided for @aboutSource.
  ///
  /// In en, this message translates to:
  /// **'Source code'**
  String get aboutSource;

  /// No description provided for @helpTitle.
  ///
  /// In en, this message translates to:
  /// **'Help and glossary'**
  String get helpTitle;

  /// No description provided for @helpShomen.
  ///
  /// In en, this message translates to:
  /// **'Shomen'**
  String get helpShomen;

  /// No description provided for @helpShomenBody.
  ///
  /// In en, this message translates to:
  /// **'The front wall of the dojo. It defines the room\'s forward direction.'**
  String get helpShomenBody;

  /// No description provided for @helpFloorZero.
  ///
  /// In en, this message translates to:
  /// **'Floor-zero'**
  String get helpFloorZero;

  /// No description provided for @helpFloorZeroBody.
  ///
  /// In en, this message translates to:
  /// **'A one-time calibration with the stick lying on the floor, red tip towards shomen, button up.'**
  String get helpFloorZeroBody;

  /// No description provided for @helpSessionZero.
  ///
  /// In en, this message translates to:
  /// **'Session-zero'**
  String get helpSessionZero;

  /// No description provided for @helpSessionZeroBody.
  ///
  /// In en, this message translates to:
  /// **'A short zero at the start of every session. It sets the heading to 0 at your practice spot.'**
  String get helpSessionZeroBody;

  /// No description provided for @helpHeadingHold.
  ///
  /// In en, this message translates to:
  /// **'Heading hold'**
  String get helpHeadingHold;

  /// No description provided for @helpHeadingHoldBody.
  ///
  /// In en, this message translates to:
  /// **'The magnetometers gently correct yaw so it does not drift. They never change tilt.'**
  String get helpHeadingHoldBody;

  /// No description provided for @helpMagCal.
  ///
  /// In en, this message translates to:
  /// **'Magnetic calibration'**
  String get helpMagCal;

  /// No description provided for @helpMagCalBody.
  ///
  /// In en, this message translates to:
  /// **'Waving the stick through every orientation lets the app remove the stick\'s own magnetic bias.'**
  String get helpMagCalBody;

  /// No description provided for @helpRedBlue.
  ///
  /// In en, this message translates to:
  /// **'Red and blue end'**
  String get helpRedBlue;

  /// No description provided for @helpRedBlueBody.
  ///
  /// In en, this message translates to:
  /// **'In the floor-zero pose red points at shomen and blue points at you.'**
  String get helpRedBlueBody;

  /// No description provided for @helpAccuracy.
  ///
  /// In en, this message translates to:
  /// **'Accuracy'**
  String get helpAccuracy;

  /// No description provided for @helpAccuracyBody.
  ///
  /// In en, this message translates to:
  /// **'Accuracy is 100 % minus the error margin. A margin of 20 % of 45° (9°) is shown as accuracy 80 %.'**
  String get helpAccuracyBody;

  /// No description provided for @welcomeTitle.
  ///
  /// In en, this message translates to:
  /// **'Welcome'**
  String get welcomeTitle;

  /// No description provided for @stepOf.
  ///
  /// In en, this message translates to:
  /// **'Step {current} of {total}'**
  String stepOf(int current, int total);

  /// No description provided for @welcomeWhatTitle.
  ///
  /// In en, this message translates to:
  /// **'Train with a sensor stick'**
  String get welcomeWhatTitle;

  /// No description provided for @welcomeWhatBody.
  ///
  /// In en, this message translates to:
  /// **'Shirotaru measures how you move a bo, replays it in 3D and coaches your thrust angles with sound, so you do not have to look at the phone.'**
  String get welcomeWhatBody;

  /// No description provided for @welcomePermTitle.
  ///
  /// In en, this message translates to:
  /// **'Why the app asks for permissions'**
  String get welcomePermTitle;

  /// No description provided for @welcomePermBody.
  ///
  /// In en, this message translates to:
  /// **'Bluetooth finds and talks to the stick. Notifications let the stick call you back to the app when someone else is holding the phone. You will see each system prompt after this explanation.'**
  String get welcomePermBody;

  /// No description provided for @welcomeConnectTitle.
  ///
  /// In en, this message translates to:
  /// **'Connect the stick'**
  String get welcomeConnectTitle;

  /// No description provided for @welcomeConnectBody.
  ///
  /// In en, this message translates to:
  /// **'Switch the stick on by pressing its button, then connect it from the Stick tab.'**
  String get welcomeConnectBody;

  /// No description provided for @welcomeFloorTitle.
  ///
  /// In en, this message translates to:
  /// **'Floor-zero'**
  String get welcomeFloorTitle;

  /// No description provided for @welcomeFloorBody.
  ///
  /// In en, this message translates to:
  /// **'Stand facing shomen. Lay the stick flat on the floor in front of you, button face up, red tip towards shomen, and hold still.'**
  String get welcomeFloorBody;

  /// No description provided for @welcomeDoneTitle.
  ///
  /// In en, this message translates to:
  /// **'You are ready'**
  String get welcomeDoneTitle;

  /// No description provided for @welcomeDoneBody.
  ///
  /// In en, this message translates to:
  /// **'Your sessions stay on this device. You can repeat any step later from the Stick tab.'**
  String get welcomeDoneBody;

  /// No description provided for @welcomeWebTitle.
  ///
  /// In en, this message translates to:
  /// **'Browser viewer'**
  String get welcomeWebTitle;

  /// No description provided for @welcomeWebBody.
  ///
  /// In en, this message translates to:
  /// **'This version views and compares recorded sessions. Import a CSV or ZIP exported from the phone app; it stays in this browser.'**
  String get welcomeWebBody;

  /// No description provided for @recordingBarLabel.
  ///
  /// In en, this message translates to:
  /// **'Recording {time}'**
  String recordingBarLabel(String time);

  /// No description provided for @importIntro.
  ///
  /// In en, this message translates to:
  /// **'Choose a ZIP, or a CSV together with its metadata file (…_meta.json). Everything stays on this device.'**
  String get importIntro;

  /// No description provided for @importChoose.
  ///
  /// In en, this message translates to:
  /// **'Choose files'**
  String get importChoose;

  /// No description provided for @importDrop.
  ///
  /// In en, this message translates to:
  /// **'Drop files here'**
  String get importDrop;

  /// No description provided for @importWorking.
  ///
  /// In en, this message translates to:
  /// **'Reading the files…'**
  String get importWorking;

  /// No description provided for @importAdded.
  ///
  /// In en, this message translates to:
  /// **'Imported'**
  String get importAdded;

  /// No description provided for @importAlready.
  ///
  /// In en, this message translates to:
  /// **'Already on this device'**
  String get importAlready;

  /// No description provided for @importFailed.
  ///
  /// In en, this message translates to:
  /// **'Could not import'**
  String get importFailed;

  /// No description provided for @importFailedLine.
  ///
  /// In en, this message translates to:
  /// **'Line {line}: {message}'**
  String importFailedLine(int line, String message);

  /// No description provided for @importApproximate.
  ///
  /// In en, this message translates to:
  /// **'No metadata: the replay is approximate.'**
  String get importApproximate;

  /// No description provided for @importV1.
  ///
  /// In en, this message translates to:
  /// **'Old format without magnetometer data: gyro only.'**
  String get importV1;

  /// No description provided for @importOpen.
  ///
  /// In en, this message translates to:
  /// **'Open'**
  String get importOpen;

  /// No description provided for @importMore.
  ///
  /// In en, this message translates to:
  /// **'Import more'**
  String get importMore;

  /// No description provided for @importMetaAlone.
  ///
  /// In en, this message translates to:
  /// **'A metadata file needs its CSV file next to it.'**
  String get importMetaAlone;

  /// No description provided for @exportDone.
  ///
  /// In en, this message translates to:
  /// **'Export saved'**
  String get exportDone;

  /// No description provided for @exportFailed.
  ///
  /// In en, this message translates to:
  /// **'Could not export this session'**
  String get exportFailed;

  /// No description provided for @exportZip.
  ///
  /// In en, this message translates to:
  /// **'ZIP with metadata'**
  String get exportZip;

  /// No description provided for @exportCsv.
  ///
  /// In en, this message translates to:
  /// **'Plain CSV'**
  String get exportCsv;

  /// No description provided for @exportCsvMetaNote.
  ///
  /// In en, this message translates to:
  /// **'The metadata file is saved next to the CSV.'**
  String get exportCsvMetaNote;

  /// No description provided for @replayPlay.
  ///
  /// In en, this message translates to:
  /// **'Play'**
  String get replayPlay;

  /// No description provided for @replayPause.
  ///
  /// In en, this message translates to:
  /// **'Pause'**
  String get replayPause;

  /// No description provided for @replayTime.
  ///
  /// In en, this message translates to:
  /// **'{current} of {total}'**
  String replayTime(String current, String total);

  /// No description provided for @replayCamera.
  ///
  /// In en, this message translates to:
  /// **'Camera'**
  String get replayCamera;

  /// No description provided for @replayCameraFront.
  ///
  /// In en, this message translates to:
  /// **'Front'**
  String get replayCameraFront;

  /// No description provided for @replayCameraUser.
  ///
  /// In en, this message translates to:
  /// **'Behind'**
  String get replayCameraUser;

  /// No description provided for @replayCameraSide.
  ///
  /// In en, this message translates to:
  /// **'Side'**
  String get replayCameraSide;

  /// No description provided for @replayCameraTop.
  ///
  /// In en, this message translates to:
  /// **'Top'**
  String get replayCameraTop;

  /// No description provided for @replayCameraFree.
  ///
  /// In en, this message translates to:
  /// **'Free'**
  String get replayCameraFree;

  /// No description provided for @replayApproxTrail.
  ///
  /// In en, this message translates to:
  /// **'Approximate tip path'**
  String get replayApproxTrail;

  /// No description provided for @replayPoseLabel.
  ///
  /// In en, this message translates to:
  /// **'Stick pose: elevation {elevation}, azimuth {azimuth}, roll {roll}'**
  String replayPoseLabel(String elevation, String azimuth, String roll);

  /// No description provided for @replayNoPose.
  ///
  /// In en, this message translates to:
  /// **'No pose at this moment (a gap in the data).'**
  String get replayNoPose;

  /// No description provided for @replayNoData.
  ///
  /// In en, this message translates to:
  /// **'This session has no usable motion data.'**
  String get replayNoData;

  /// No description provided for @replayElevation.
  ///
  /// In en, this message translates to:
  /// **'Elevation'**
  String get replayElevation;

  /// No description provided for @replayAzimuth.
  ///
  /// In en, this message translates to:
  /// **'Azimuth'**
  String get replayAzimuth;

  /// No description provided for @replayRoll.
  ///
  /// In en, this message translates to:
  /// **'Roll'**
  String get replayRoll;

  /// No description provided for @replayErrXY.
  ///
  /// In en, this message translates to:
  /// **'Left–right error'**
  String get replayErrXY;

  /// No description provided for @replayErrXZ.
  ///
  /// In en, this message translates to:
  /// **'Up–down error'**
  String get replayErrXZ;

  /// No description provided for @replayErrYZ.
  ///
  /// In en, this message translates to:
  /// **'Twist error'**
  String get replayErrYZ;

  /// No description provided for @replayHeading.
  ///
  /// In en, this message translates to:
  /// **'Heading'**
  String get replayHeading;

  /// No description provided for @replayHeadingMag.
  ///
  /// In en, this message translates to:
  /// **'Held by the magnetic field'**
  String get replayHeadingMag;

  /// No description provided for @replayHeadingGyro.
  ///
  /// In en, this message translates to:
  /// **'Gyro only'**
  String get replayHeadingGyro;

  /// No description provided for @chartsEmptyTitle.
  ///
  /// In en, this message translates to:
  /// **'Pick sessions to chart'**
  String get chartsEmptyTitle;

  /// No description provided for @chartsEmptyMessage.
  ///
  /// In en, this message translates to:
  /// **'Select one to four sessions in the list and choose Compare, or open a session and its Chart tab.'**
  String get chartsEmptyMessage;

  /// No description provided for @chartsSessions.
  ///
  /// In en, this message translates to:
  /// **'Sessions'**
  String get chartsSessions;

  /// No description provided for @chartsAddSession.
  ///
  /// In en, this message translates to:
  /// **'Add a session'**
  String get chartsAddSession;

  /// No description provided for @chartsRemoveSession.
  ///
  /// In en, this message translates to:
  /// **'Remove {name}'**
  String chartsRemoveSession(String name);

  /// No description provided for @chartsSeries.
  ///
  /// In en, this message translates to:
  /// **'Series'**
  String get chartsSeries;

  /// No description provided for @chartsPickerTitle.
  ///
  /// In en, this message translates to:
  /// **'Choose series'**
  String get chartsPickerTitle;

  /// No description provided for @chartsEnd.
  ///
  /// In en, this message translates to:
  /// **'End'**
  String get chartsEnd;

  /// No description provided for @chartsQuantity.
  ///
  /// In en, this message translates to:
  /// **'Quantity'**
  String get chartsQuantity;

  /// No description provided for @chartsAxis.
  ///
  /// In en, this message translates to:
  /// **'Axis'**
  String get chartsAxis;

  /// No description provided for @endStick.
  ///
  /// In en, this message translates to:
  /// **'Stick (combined)'**
  String get endStick;

  /// No description provided for @combinedName.
  ///
  /// In en, this message translates to:
  /// **'combined'**
  String get combinedName;

  /// No description provided for @qAccelRaw.
  ///
  /// In en, this message translates to:
  /// **'Accelerometer (counts)'**
  String get qAccelRaw;

  /// No description provided for @qGyroRaw.
  ///
  /// In en, this message translates to:
  /// **'Gyroscope (counts)'**
  String get qGyroRaw;

  /// No description provided for @qMagRaw.
  ///
  /// In en, this message translates to:
  /// **'Magnetometer (counts)'**
  String get qMagRaw;

  /// No description provided for @qAccelSi.
  ///
  /// In en, this message translates to:
  /// **'Acceleration'**
  String get qAccelSi;

  /// No description provided for @qGyroSi.
  ///
  /// In en, this message translates to:
  /// **'Angular rate'**
  String get qGyroSi;

  /// No description provided for @qMagSi.
  ///
  /// In en, this message translates to:
  /// **'Magnetic field'**
  String get qMagSi;

  /// No description provided for @qLinAccel.
  ///
  /// In en, this message translates to:
  /// **'Movement (gravity removed)'**
  String get qLinAccel;

  /// No description provided for @qAngAccel.
  ///
  /// In en, this message translates to:
  /// **'Angular acceleration'**
  String get qAngAccel;

  /// No description provided for @qTipSpeed.
  ///
  /// In en, this message translates to:
  /// **'Tip speed'**
  String get qTipSpeed;

  /// No description provided for @qTipDisagreement.
  ///
  /// In en, this message translates to:
  /// **'Tip gyro disagreement'**
  String get qTipDisagreement;

  /// No description provided for @qMagDisagreement.
  ///
  /// In en, this message translates to:
  /// **'Magnetometer disagreement'**
  String get qMagDisagreement;

  /// No description provided for @qMagDip.
  ///
  /// In en, this message translates to:
  /// **'Field dip angle'**
  String get qMagDip;

  /// No description provided for @qMagTrust.
  ///
  /// In en, this message translates to:
  /// **'Magnetic trust'**
  String get qMagTrust;

  /// No description provided for @qYawSigma.
  ///
  /// In en, this message translates to:
  /// **'Yaw uncertainty'**
  String get qYawSigma;

  /// No description provided for @qOrientation.
  ///
  /// In en, this message translates to:
  /// **'Orientation'**
  String get qOrientation;

  /// No description provided for @qPlaneErr.
  ///
  /// In en, this message translates to:
  /// **'Plane error'**
  String get qPlaneErr;

  /// No description provided for @qAccuracy.
  ///
  /// In en, this message translates to:
  /// **'Accuracy'**
  String get qAccuracy;

  /// No description provided for @axisX.
  ///
  /// In en, this message translates to:
  /// **'X'**
  String get axisX;

  /// No description provided for @axisY.
  ///
  /// In en, this message translates to:
  /// **'Y'**
  String get axisY;

  /// No description provided for @axisZ.
  ///
  /// In en, this message translates to:
  /// **'Z'**
  String get axisZ;

  /// No description provided for @axisMag.
  ///
  /// In en, this message translates to:
  /// **'magnitude'**
  String get axisMag;

  /// No description provided for @axisRoll.
  ///
  /// In en, this message translates to:
  /// **'roll'**
  String get axisRoll;

  /// No description provided for @axisPitch.
  ///
  /// In en, this message translates to:
  /// **'pitch'**
  String get axisPitch;

  /// No description provided for @axisYaw.
  ///
  /// In en, this message translates to:
  /// **'yaw'**
  String get axisYaw;

  /// No description provided for @axisXY.
  ///
  /// In en, this message translates to:
  /// **'left–right (XY)'**
  String get axisXY;

  /// No description provided for @axisXZ.
  ///
  /// In en, this message translates to:
  /// **'up–down (XZ)'**
  String get axisXZ;

  /// No description provided for @axisYZ.
  ///
  /// In en, this message translates to:
  /// **'twist (YZ)'**
  String get axisYZ;

  /// No description provided for @tipsLabel.
  ///
  /// In en, this message translates to:
  /// **'Tips'**
  String get tipsLabel;

  /// No description provided for @tipsSeparate.
  ///
  /// In en, this message translates to:
  /// **'Separate'**
  String get tipsSeparate;

  /// No description provided for @tipsCombined.
  ///
  /// In en, this message translates to:
  /// **'Combined'**
  String get tipsCombined;

  /// No description provided for @tipsBoth.
  ///
  /// In en, this message translates to:
  /// **'Both'**
  String get tipsBoth;

  /// No description provided for @frameLabel.
  ///
  /// In en, this message translates to:
  /// **'Frame'**
  String get frameLabel;

  /// No description provided for @frameRoom.
  ///
  /// In en, this message translates to:
  /// **'Room'**
  String get frameRoom;

  /// No description provided for @frameBody.
  ///
  /// In en, this message translates to:
  /// **'Stick'**
  String get frameBody;

  /// No description provided for @chartsXAxis.
  ///
  /// In en, this message translates to:
  /// **'X axis'**
  String get chartsXAxis;

  /// No description provided for @chartsXTime.
  ///
  /// In en, this message translates to:
  /// **'Time (s)'**
  String get chartsXTime;

  /// No description provided for @chartsLimitTraces.
  ///
  /// In en, this message translates to:
  /// **'At most 8 traces can be shown at once.'**
  String get chartsLimitTraces;

  /// No description provided for @chartsLimitUnits.
  ///
  /// In en, this message translates to:
  /// **'A chart can show two different units at most.'**
  String get chartsLimitUnits;

  /// No description provided for @chartsLimitSessions.
  ///
  /// In en, this message translates to:
  /// **'At most 4 sessions can be overlaid.'**
  String get chartsLimitSessions;

  /// No description provided for @chartsRawHidden.
  ///
  /// In en, this message translates to:
  /// **'Raw counts are per sensor, so Combined mode hides them.'**
  String get chartsRawHidden;

  /// No description provided for @chartsDataTable.
  ///
  /// In en, this message translates to:
  /// **'Data table'**
  String get chartsDataTable;

  /// No description provided for @chartsTableSeries.
  ///
  /// In en, this message translates to:
  /// **'Series'**
  String get chartsTableSeries;

  /// No description provided for @chartsTableNow.
  ///
  /// In en, this message translates to:
  /// **'At cursor'**
  String get chartsTableNow;

  /// No description provided for @chartsTableMin.
  ///
  /// In en, this message translates to:
  /// **'Lowest'**
  String get chartsTableMin;

  /// No description provided for @chartsTableMax.
  ///
  /// In en, this message translates to:
  /// **'Highest'**
  String get chartsTableMax;

  /// No description provided for @chartsTableMean.
  ///
  /// In en, this message translates to:
  /// **'Mean'**
  String get chartsTableMean;

  /// No description provided for @chartsSummary.
  ///
  /// In en, this message translates to:
  /// **'{count} series. {details}'**
  String chartsSummary(int count, String details);

  /// No description provided for @chartsSummaryItem.
  ///
  /// In en, this message translates to:
  /// **'{name}: lowest {min}, highest {max}, mean {mean}.'**
  String chartsSummaryItem(String name, String min, String max, String mean);

  /// No description provided for @chartsTraceName.
  ///
  /// In en, this message translates to:
  /// **'{session} · {series}'**
  String chartsTraceName(String session, String series);

  /// No description provided for @chartsNoData.
  ///
  /// In en, this message translates to:
  /// **'No data in this range.'**
  String get chartsNoData;

  /// No description provided for @chartsResetZoom.
  ///
  /// In en, this message translates to:
  /// **'Show everything'**
  String get chartsResetZoom;

  /// No description provided for @chartsOffset.
  ///
  /// In en, this message translates to:
  /// **'Time offset {name}'**
  String chartsOffset(String name);

  /// No description provided for @chartsSavePreset.
  ///
  /// In en, this message translates to:
  /// **'Save as preset'**
  String get chartsSavePreset;

  /// No description provided for @chartsPresets.
  ///
  /// In en, this message translates to:
  /// **'Presets'**
  String get chartsPresets;

  /// No description provided for @chartsPresetName.
  ///
  /// In en, this message translates to:
  /// **'Preset name'**
  String get chartsPresetName;

  /// No description provided for @chartsPresetSaved.
  ///
  /// In en, this message translates to:
  /// **'Preset saved'**
  String get chartsPresetSaved;

  /// No description provided for @chartsPresetNotFound.
  ///
  /// In en, this message translates to:
  /// **'This preset is not on this device.'**
  String get chartsPresetNotFound;

  /// No description provided for @chartsLegendGap.
  ///
  /// In en, this message translates to:
  /// **'Hatched: a gap in the data'**
  String get chartsLegendGap;

  /// No description provided for @chartsLegendClipped.
  ///
  /// In en, this message translates to:
  /// **'Dotted: sensor at full scale'**
  String get chartsLegendClipped;

  /// No description provided for @chartsError.
  ///
  /// In en, this message translates to:
  /// **'These series could not be read.'**
  String get chartsError;

  /// No description provided for @chartsRangeLabel.
  ///
  /// In en, this message translates to:
  /// **'Visible range'**
  String get chartsRangeLabel;

  /// No description provided for @chartsCursorAt.
  ///
  /// In en, this message translates to:
  /// **'Cursor at {time}'**
  String chartsCursorAt(String time);

  /// No description provided for @chartsOptions.
  ///
  /// In en, this message translates to:
  /// **'Options'**
  String get chartsOptions;
}

class _AppLocalizationsDelegate
    extends LocalizationsDelegate<AppLocalizations> {
  const _AppLocalizationsDelegate();

  @override
  Future<AppLocalizations> load(Locale locale) {
    return SynchronousFuture<AppLocalizations>(lookupAppLocalizations(locale));
  }

  @override
  bool isSupported(Locale locale) =>
      <String>['en', 'fi', 'ja'].contains(locale.languageCode);

  @override
  bool shouldReload(_AppLocalizationsDelegate old) => false;
}

AppLocalizations lookupAppLocalizations(Locale locale) {
  // Lookup logic when only language code is specified.
  switch (locale.languageCode) {
    case 'en':
      return AppLocalizationsEn();
    case 'fi':
      return AppLocalizationsFi();
    case 'ja':
      return AppLocalizationsJa();
  }

  throw FlutterError(
    'AppLocalizations.delegate failed to load unsupported locale "$locale". This is likely '
    'an issue with the localizations generation tool. Please file an issue '
    'on GitHub with a reproducible sample app and the gen-l10n configuration '
    'that was used.',
  );
}
