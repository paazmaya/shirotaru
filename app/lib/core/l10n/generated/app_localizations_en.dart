// ignore: unused_import
import 'package:intl/intl.dart' as intl;

import 'app_localizations.dart';

// ignore_for_file: type=lint

/// The translations for English (`en`).
class AppLocalizationsEn extends AppLocalizations {
  AppLocalizationsEn([String locale = 'en']) : super(locale);

  @override
  String get appTitle => 'Shirotaru';

  @override
  String get navLive => 'Live';

  @override
  String get navSessions => 'Sessions';

  @override
  String get navCharts => 'Charts';

  @override
  String get navStick => 'Stick';

  @override
  String get navSettings => 'Settings';

  @override
  String get endRedName => 'Red end';

  @override
  String get endBlueName => 'Blue end';

  @override
  String get endRedLetter => 'R';

  @override
  String get endBlueLetter => 'B';

  @override
  String get statusConnected => 'Stick connected';

  @override
  String get actionStop => 'Stop';

  @override
  String get statusNotConnected => 'Stick not connected';

  @override
  String get actionCopyLink => 'Copy link';

  @override
  String get linkCopied => 'Link copied';

  @override
  String get actionDelete => 'Delete';

  @override
  String get actionExport => 'Export';

  @override
  String get actionImport => 'Import';

  @override
  String get actionCancel => 'Cancel';

  @override
  String get actionUndo => 'Undo';

  @override
  String get actionBack => 'Back';

  @override
  String get actionNext => 'Next';

  @override
  String get actionSkip => 'Skip';

  @override
  String get actionDone => 'Done';

  @override
  String get actionClear => 'Clear';

  @override
  String get actionRetry => 'Try again';

  @override
  String get actionConfirmDelete => 'Delete everything';

  @override
  String get loading => 'Loading…';

  @override
  String get errorGenericTitle => 'Something went wrong';

  @override
  String get errorGenericMessage =>
      'Try again. If it keeps happening, copy the diagnostics from the Stick panel.';

  @override
  String get notFoundTitle => 'Page not found';

  @override
  String get notFoundMessage =>
      'This address does not lead anywhere in Shirotaru.';

  @override
  String get notFoundAction => 'Go to the start';

  @override
  String get notOnDeviceTitle => 'Not on this device';

  @override
  String get notOnDeviceMessage =>
      'This session is not stored here. Import its file to open it.';

  @override
  String get notOnWebTitle => 'Not available in the browser';

  @override
  String get notOnWebMessage =>
      'Live practice and the stick panel need the phone app. The browser version views and compares recorded sessions.';

  @override
  String get comingNextTitle => 'Coming next';

  @override
  String get comingNextMessage =>
      'This view is not built yet, but its address already works and is remembered.';

  @override
  String get liveTitle => 'Live';

  @override
  String get drillsTitle => 'Drill presets';

  @override
  String get chartsTitle => 'Charts';

  @override
  String get stickTitle => 'Stick';

  @override
  String get zeroTitle => 'Zero reset';

  @override
  String get floorZeroTitle => 'Floor-zero calibration';

  @override
  String get magCalTitle => 'Magnetic calibration';

  @override
  String get diagnosticsTitle => 'Diagnostics';

  @override
  String get importTitle => 'Import sessions';

  @override
  String get sessionsTitle => 'Sessions';

  @override
  String get sessionsEmptyMobileTitle => 'Record your first session';

  @override
  String get sessionsEmptyMobileMessage =>
      'Connect the stick and record. Sessions are stored only on this device.';

  @override
  String get sessionsEmptyMobileAction => 'Go to Live';

  @override
  String get sessionsEmptyWebTitle => 'Import a CSV or ZIP';

  @override
  String get sessionsEmptyWebMessage =>
      'Imported sessions stay in this browser and never leave it.';

  @override
  String get sessionsEmptyFilteredTitle => 'No session matches';

  @override
  String get sessionsEmptyFilteredMessage => 'Change or clear the filters.';

  @override
  String get sessionsClearFilters => 'Clear filters';

  @override
  String sessionsSelected(int count) {
    return '$count selected';
  }

  @override
  String get actionCompare => 'Compare in charts';

  @override
  String get filterSearchHint => 'Search name or notes';

  @override
  String get filterHasGaps => 'Has gaps';

  @override
  String get sortNewest => 'Newest first';

  @override
  String get sortOldest => 'Oldest first';

  @override
  String get sortLongest => 'Longest first';

  @override
  String get groupDay => 'By day';

  @override
  String get groupWeek => 'By week';

  @override
  String get groupNone => 'No grouping';

  @override
  String get modeFree => 'Free';

  @override
  String get modeDrill => 'Thrust drill';

  @override
  String get modeFollow => 'Follow a path';

  @override
  String weekOf(String date) {
    return 'Week of $date';
  }

  @override
  String get sessionUnnamed => 'Untitled session';

  @override
  String get sessionFlagGaps => 'Gaps';

  @override
  String get sessionFlagInterrupted => 'Interrupted';

  @override
  String get sessionFlagImported => 'Imported';

  @override
  String get sessionDeleted => 'Session deleted';

  @override
  String get tabOverview => 'Overview';

  @override
  String get tabReplay => 'Replay';

  @override
  String get tabChart => 'Chart';

  @override
  String get tabTiming => 'Timing';

  @override
  String get tabLineage => 'Lineage';

  @override
  String get detailName => 'Name';

  @override
  String get detailNotes => 'Notes';

  @override
  String get detailDate => 'Date';

  @override
  String get detailDuration => 'Duration';

  @override
  String get detailMode => 'Mode';

  @override
  String get detailAccuracy => 'Accuracy';

  @override
  String get detailNoScore => 'No score yet';

  @override
  String get detailFirmware => 'Firmware';

  @override
  String get detailReferenceMissing => 'Reference not on this device';

  @override
  String get detailApproximate =>
      'Imported without metadata: replay is approximate.';

  @override
  String get settingsTitle => 'Settings';

  @override
  String get settingsSearchHint => 'Search settings';

  @override
  String get settingsNoMatch => 'No setting matches';

  @override
  String get sectionTraining => 'Training';

  @override
  String get sectionStick => 'Stick';

  @override
  String get sectionAudio => 'Audio';

  @override
  String get sectionDisplay => 'Display';

  @override
  String get sectionUnits => 'Units';

  @override
  String get sectionCharts => 'Charts';

  @override
  String get sectionLanguage => 'Language';

  @override
  String get sectionData => 'Data';

  @override
  String get settingMargin => 'Default accuracy';

  @override
  String get settingMarginHelp => 'Lower the error margin as you improve.';

  @override
  String accuracyValue(int percent, String degrees) {
    return '$percent % (±$degrees°)';
  }

  @override
  String get settingCueVolume => 'Cue volume';

  @override
  String get settingCuePitch => 'Cue pitch';

  @override
  String get settingMinCue => 'Shortest cue interval';

  @override
  String get settingAutoReconnect => 'Reconnect automatically';

  @override
  String get settingAutoReconnectHelp =>
      'Reconnects to the remembered stick. It never resumes a recording by itself.';

  @override
  String get settingBattery => 'Battery warning level';

  @override
  String get settingMagAssist => 'Magnetometer assist';

  @override
  String get settingMagSensitivity => 'Magnetic disturbance sensitivity';

  @override
  String get settingAutoZero => 'Auto session-zero';

  @override
  String get settingAutoZeroHelp =>
      'Zero after about 2 seconds of stillness instead of waiting for a click.';

  @override
  String get settingLongPress => 'Long-press threshold';

  @override
  String get settingClipVolume => 'Warning clip volume';

  @override
  String get settingTheme => 'Theme';

  @override
  String get settingKeepAwake => 'Keep screen on in Live';

  @override
  String get settingReduceMotion => 'Reduce motion';

  @override
  String get setting3dDetail => '3D detail';

  @override
  String get settingAngles => 'Angles';

  @override
  String get settingAccel => 'Acceleration';

  @override
  String get settingRate => 'Angular rate';

  @override
  String get settingField => 'Magnetic field';

  @override
  String get settingTipsMode => 'Default tips mode';

  @override
  String get settingFrame => 'Default frame for combined values';

  @override
  String get settingLanguage => 'App and clip language';

  @override
  String get settingExportFormat => 'Default export format';

  @override
  String get settingResetSettings => 'Reset settings to defaults';

  @override
  String get settingClearUiState => 'Clear remembered screens and filters';

  @override
  String get settingDeleteAll => 'Delete all data';

  @override
  String get settingDeleteAllHelp =>
      'Removes every session and preset from this device. This cannot be undone.';

  @override
  String get settingDeleteAllConfirm => 'Delete all sessions and presets?';

  @override
  String get settingsResetDone => 'Settings reset';

  @override
  String get settingsClearedDone => 'Remembered screens cleared';

  @override
  String get storageUsage => 'Storage used';

  @override
  String storageSessions(int count) {
    return '$count sessions';
  }

  @override
  String get choiceSystem => 'System';

  @override
  String get choiceOn => 'On';

  @override
  String get choiceOff => 'Off';

  @override
  String get choiceAuto => 'Auto';

  @override
  String get choiceLight => 'Light';

  @override
  String get choiceDark => 'Dark';

  @override
  String get choiceLow => 'Low';

  @override
  String get choiceMedium => 'Medium';

  @override
  String get choiceHigh => 'High';

  @override
  String get choiceCombined => 'Combined';

  @override
  String get choiceSeparate => 'Separate';

  @override
  String get choiceBoth => 'Both';

  @override
  String get choiceRoom => 'Room';

  @override
  String get choiceBody => 'Body';

  @override
  String get choiceZip => 'ZIP with metadata';

  @override
  String get choiceCsv => 'Plain CSV';

  @override
  String get choiceEnglish => 'English';

  @override
  String get choiceFinnish => 'Suomi';

  @override
  String get choiceJapanese => '日本語';

  @override
  String get unitDegrees => '° (degrees)';

  @override
  String get unitRadians => 'rad';

  @override
  String get unitMps2 => 'm/s²';

  @override
  String get unitG => 'g';

  @override
  String get unitDps => '°/s';

  @override
  String get unitRadps => 'rad/s';

  @override
  String get unitMicrotesla => 'µT';

  @override
  String get unitGauss => 'gauss';

  @override
  String valuePercent(int value) {
    return '$value %';
  }

  @override
  String valueMs(int value) {
    return '$value ms';
  }

  @override
  String valueHz(int value) {
    return '$value Hz';
  }

  @override
  String get aboutTitle => 'About';

  @override
  String get aboutAppVersion => 'App version';

  @override
  String get aboutCoreVersion => 'Rust core';

  @override
  String get aboutProtocol => 'Wire protocol';

  @override
  String get aboutCoreUnavailable => 'Not loaded';

  @override
  String get aboutStorageDevice =>
      'Your sessions are stored only on this device.';

  @override
  String get aboutStorageBrowser =>
      'Your sessions are stored only in this browser.';

  @override
  String get aboutLicenses => 'Licences';

  @override
  String get aboutSource => 'Source code';

  @override
  String get helpTitle => 'Help and glossary';

  @override
  String get helpShomen => 'Shomen';

  @override
  String get helpShomenBody =>
      'The front wall of the dojo. It defines the room\'s forward direction.';

  @override
  String get helpFloorZero => 'Floor-zero';

  @override
  String get helpFloorZeroBody =>
      'A one-time calibration with the stick lying on the floor, red tip towards shomen, button up.';

  @override
  String get helpSessionZero => 'Session-zero';

  @override
  String get helpSessionZeroBody =>
      'A short zero at the start of every session. It sets the heading to 0 at your practice spot.';

  @override
  String get helpHeadingHold => 'Heading hold';

  @override
  String get helpHeadingHoldBody =>
      'The magnetometers gently correct yaw so it does not drift. They never change tilt.';

  @override
  String get helpMagCal => 'Magnetic calibration';

  @override
  String get helpMagCalBody =>
      'Waving the stick through every orientation lets the app remove the stick\'s own magnetic bias.';

  @override
  String get helpRedBlue => 'Red and blue end';

  @override
  String get helpRedBlueBody =>
      'In the floor-zero pose red points at shomen and blue points at you.';

  @override
  String get helpAccuracy => 'Accuracy';

  @override
  String get helpAccuracyBody =>
      'Accuracy is 100 % minus the error margin. A margin of 20 % of 45° (9°) is shown as accuracy 80 %.';

  @override
  String get welcomeTitle => 'Welcome';

  @override
  String stepOf(int current, int total) {
    return 'Step $current of $total';
  }

  @override
  String get welcomeWhatTitle => 'Train with a sensor stick';

  @override
  String get welcomeWhatBody =>
      'Shirotaru measures how you move a bo, replays it in 3D and coaches your thrust angles with sound, so you do not have to look at the phone.';

  @override
  String get welcomePermTitle => 'Why the app asks for permissions';

  @override
  String get welcomePermBody =>
      'Bluetooth finds and talks to the stick. Notifications let the stick call you back to the app when someone else is holding the phone. You will see each system prompt after this explanation.';

  @override
  String get welcomeConnectTitle => 'Connect the stick';

  @override
  String get welcomeConnectBody =>
      'Switch the stick on by pressing its button, then connect it from the Stick tab.';

  @override
  String get welcomeFloorTitle => 'Floor-zero';

  @override
  String get welcomeFloorBody =>
      'Stand facing shomen. Lay the stick flat on the floor in front of you, button face up, red tip towards shomen, and hold still.';

  @override
  String get welcomeDoneTitle => 'You are ready';

  @override
  String get welcomeDoneBody =>
      'Your sessions stay on this device. You can repeat any step later from the Stick tab.';

  @override
  String get welcomeWebTitle => 'Browser viewer';

  @override
  String get welcomeWebBody =>
      'This version views and compares recorded sessions. Import a CSV or ZIP exported from the phone app; it stays in this browser.';

  @override
  String recordingBarLabel(String time) {
    return 'Recording $time';
  }

  @override
  String get importIntro =>
      'Choose a ZIP, or a CSV together with its metadata file (…_meta.json). Everything stays on this device.';

  @override
  String get importChoose => 'Choose files';

  @override
  String get importDrop => 'Drop files here';

  @override
  String get importWorking => 'Reading the files…';

  @override
  String get importAdded => 'Imported';

  @override
  String get importAlready => 'Already on this device';

  @override
  String get importFailed => 'Could not import';

  @override
  String importFailedLine(int line, String message) {
    return 'Line $line: $message';
  }

  @override
  String get importApproximate => 'No metadata: the replay is approximate.';

  @override
  String get importV1 => 'Old format without magnetometer data: gyro only.';

  @override
  String get importOpen => 'Open';

  @override
  String get importMore => 'Import more';

  @override
  String get importMetaAlone =>
      'A metadata file needs its CSV file next to it.';

  @override
  String get exportDone => 'Export saved';

  @override
  String get exportFailed => 'Could not export this session';

  @override
  String get exportZip => 'ZIP with metadata';

  @override
  String get exportCsv => 'Plain CSV';

  @override
  String get exportCsvMetaNote => 'The metadata file is saved next to the CSV.';

  @override
  String get replayPlay => 'Play';

  @override
  String get replayPause => 'Pause';

  @override
  String replayTime(String current, String total) {
    return '$current of $total';
  }

  @override
  String get replayCamera => 'Camera';

  @override
  String get replayCameraFront => 'Front';

  @override
  String get replayCameraUser => 'Behind';

  @override
  String get replayCameraSide => 'Side';

  @override
  String get replayCameraTop => 'Top';

  @override
  String get replayCameraFree => 'Free';

  @override
  String get replayApproxTrail => 'Approximate tip path';

  @override
  String replayPoseLabel(String elevation, String azimuth, String roll) {
    return 'Stick pose: elevation $elevation, azimuth $azimuth, roll $roll';
  }

  @override
  String get replayNoPose => 'No pose at this moment (a gap in the data).';

  @override
  String get replayNoData => 'This session has no usable motion data.';

  @override
  String get replayElevation => 'Elevation';

  @override
  String get replayAzimuth => 'Azimuth';

  @override
  String get replayRoll => 'Roll';

  @override
  String get replayErrXY => 'Left–right error';

  @override
  String get replayErrXZ => 'Up–down error';

  @override
  String get replayErrYZ => 'Twist error';

  @override
  String get replayHeading => 'Heading';

  @override
  String get replayHeadingMag => 'Held by the magnetic field';

  @override
  String get replayHeadingGyro => 'Gyro only';

  @override
  String get chartsEmptyTitle => 'Pick sessions to chart';

  @override
  String get chartsEmptyMessage =>
      'Select one to four sessions in the list and choose Compare, or open a session and its Chart tab.';

  @override
  String get chartsSessions => 'Sessions';

  @override
  String get chartsAddSession => 'Add a session';

  @override
  String chartsRemoveSession(String name) {
    return 'Remove $name';
  }

  @override
  String get chartsSeries => 'Series';

  @override
  String get chartsPickerTitle => 'Choose series';

  @override
  String get chartsEnd => 'End';

  @override
  String get chartsQuantity => 'Quantity';

  @override
  String get chartsAxis => 'Axis';

  @override
  String get endStick => 'Stick (combined)';

  @override
  String get combinedName => 'combined';

  @override
  String get qAccelRaw => 'Accelerometer (counts)';

  @override
  String get qGyroRaw => 'Gyroscope (counts)';

  @override
  String get qMagRaw => 'Magnetometer (counts)';

  @override
  String get qAccelSi => 'Acceleration';

  @override
  String get qGyroSi => 'Angular rate';

  @override
  String get qMagSi => 'Magnetic field';

  @override
  String get qLinAccel => 'Movement (gravity removed)';

  @override
  String get qAngAccel => 'Angular acceleration';

  @override
  String get qTipSpeed => 'Tip speed';

  @override
  String get qTipDisagreement => 'Tip gyro disagreement';

  @override
  String get qMagDisagreement => 'Magnetometer disagreement';

  @override
  String get qMagDip => 'Field dip angle';

  @override
  String get qMagTrust => 'Magnetic trust';

  @override
  String get qYawSigma => 'Yaw uncertainty';

  @override
  String get qOrientation => 'Orientation';

  @override
  String get qPlaneErr => 'Plane error';

  @override
  String get qAccuracy => 'Accuracy';

  @override
  String get axisX => 'X';

  @override
  String get axisY => 'Y';

  @override
  String get axisZ => 'Z';

  @override
  String get axisMag => 'magnitude';

  @override
  String get axisRoll => 'roll';

  @override
  String get axisPitch => 'pitch';

  @override
  String get axisYaw => 'yaw';

  @override
  String get axisXY => 'left–right (XY)';

  @override
  String get axisXZ => 'up–down (XZ)';

  @override
  String get axisYZ => 'twist (YZ)';

  @override
  String get tipsLabel => 'Tips';

  @override
  String get tipsSeparate => 'Separate';

  @override
  String get tipsCombined => 'Combined';

  @override
  String get tipsBoth => 'Both';

  @override
  String get frameLabel => 'Frame';

  @override
  String get frameRoom => 'Room';

  @override
  String get frameBody => 'Stick';

  @override
  String get chartsXAxis => 'X axis';

  @override
  String get chartsXTime => 'Time (s)';

  @override
  String get chartsLimitTraces => 'At most 8 traces can be shown at once.';

  @override
  String get chartsLimitUnits =>
      'A chart can show two different units at most.';

  @override
  String get chartsLimitSessions => 'At most 4 sessions can be overlaid.';

  @override
  String get chartsRawHidden =>
      'Raw counts are per sensor, so Combined mode hides them.';

  @override
  String get chartsDataTable => 'Data table';

  @override
  String get chartsTableSeries => 'Series';

  @override
  String get chartsTableNow => 'At cursor';

  @override
  String get chartsTableMin => 'Lowest';

  @override
  String get chartsTableMax => 'Highest';

  @override
  String get chartsTableMean => 'Mean';

  @override
  String chartsSummary(int count, String details) {
    return '$count series. $details';
  }

  @override
  String chartsSummaryItem(String name, String min, String max, String mean) {
    return '$name: lowest $min, highest $max, mean $mean.';
  }

  @override
  String chartsTraceName(String session, String series) {
    return '$session · $series';
  }

  @override
  String get chartsNoData => 'No data in this range.';

  @override
  String get chartsResetZoom => 'Show everything';

  @override
  String chartsOffset(String name) {
    return 'Time offset $name';
  }

  @override
  String get chartsSavePreset => 'Save as preset';

  @override
  String get chartsPresets => 'Presets';

  @override
  String get chartsPresetName => 'Preset name';

  @override
  String get chartsPresetSaved => 'Preset saved';

  @override
  String get chartsPresetNotFound => 'This preset is not on this device.';

  @override
  String get chartsLegendGap => 'Hatched: a gap in the data';

  @override
  String get chartsLegendClipped => 'Dotted: sensor at full scale';

  @override
  String get chartsError => 'These series could not be read.';

  @override
  String get chartsRangeLabel => 'Visible range';

  @override
  String chartsCursorAt(String time) {
    return 'Cursor at $time';
  }

  @override
  String get chartsOptions => 'Options';
}
