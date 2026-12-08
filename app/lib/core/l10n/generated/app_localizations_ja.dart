// ignore: unused_import
import 'package:intl/intl.dart' as intl;

import 'app_localizations.dart';

// ignore_for_file: type=lint

/// The translations for Japanese (`ja`).
class AppLocalizationsJa extends AppLocalizations {
  AppLocalizationsJa([String locale = 'ja']) : super(locale);

  @override
  String get appTitle => '白樽';

  @override
  String get navLive => 'ライブ';

  @override
  String get navSessions => '記録';

  @override
  String get navCharts => 'グラフ';

  @override
  String get navStick => 'スティック';

  @override
  String get navSettings => '設定';

  @override
  String get endRedName => '赤側';

  @override
  String get endBlueName => '青側';

  @override
  String get endRedLetter => '赤';

  @override
  String get endBlueLetter => '青';

  @override
  String get statusConnected => 'スティック接続済み';

  @override
  String get actionStop => '停止';

  @override
  String get statusNotConnected => 'スティック未接続';

  @override
  String get actionCopyLink => 'リンクをコピー';

  @override
  String get linkCopied => 'リンクをコピーしました';

  @override
  String get actionDelete => '削除';

  @override
  String get actionExport => '書き出し';

  @override
  String get actionImport => '読み込み';

  @override
  String get actionCancel => 'キャンセル';

  @override
  String get actionUndo => '元に戻す';

  @override
  String get actionBack => '戻る';

  @override
  String get actionNext => '次へ';

  @override
  String get actionSkip => 'スキップ';

  @override
  String get actionDone => '完了';

  @override
  String get actionClear => 'クリア';

  @override
  String get actionRetry => 'もう一度';

  @override
  String get actionConfirmDelete => 'すべて削除';

  @override
  String get loading => '読み込み中…';

  @override
  String get errorGenericTitle => '問題が発生しました';

  @override
  String get errorGenericMessage =>
      'もう一度お試しください。繰り返す場合は、スティック画面から診断情報をコピーしてください。';

  @override
  String get notFoundTitle => 'ページが見つかりません';

  @override
  String get notFoundMessage => 'このアドレスは白樽内のどこにもつながっていません。';

  @override
  String get notFoundAction => '最初に戻る';

  @override
  String get notOnDeviceTitle => 'この端末にはありません';

  @override
  String get notOnDeviceMessage => 'このセッションはここに保存されていません。ファイルを読み込んで開いてください。';

  @override
  String get notOnWebTitle => 'ブラウザでは利用できません';

  @override
  String get notOnWebMessage =>
      'ライブ練習とスティック画面にはスマホアプリが必要です。ブラウザ版では記録の閲覧と比較ができます。';

  @override
  String get comingNextTitle => '次に実装予定';

  @override
  String get comingNextMessage => 'この画面はまだ作成中ですが、アドレスはすでに利用でき、記憶されます。';

  @override
  String get liveTitle => 'ライブ';

  @override
  String get drillsTitle => 'ドリルのプリセット';

  @override
  String get chartsTitle => 'グラフ';

  @override
  String get stickTitle => 'スティック';

  @override
  String get zeroTitle => 'ゼロリセット';

  @override
  String get floorZeroTitle => '床ゼロ校正';

  @override
  String get magCalTitle => '磁気校正';

  @override
  String get diagnosticsTitle => '診断';

  @override
  String get importTitle => 'セッションの読み込み';

  @override
  String get sessionsTitle => '記録';

  @override
  String get sessionsEmptyMobileTitle => '最初の記録を作りましょう';

  @override
  String get sessionsEmptyMobileMessage => 'スティックを接続して記録します。記録はこの端末にのみ保存されます。';

  @override
  String get sessionsEmptyMobileAction => 'ライブへ';

  @override
  String get sessionsEmptyWebTitle => 'CSV または ZIP を読み込む';

  @override
  String get sessionsEmptyWebMessage => '読み込んだセッションはこのブラウザ内にのみ保存されます。';

  @override
  String get sessionsEmptyFilteredTitle => '一致するセッションがありません';

  @override
  String get sessionsEmptyFilteredMessage => 'フィルターを変更するかクリアしてください。';

  @override
  String get sessionsClearFilters => 'フィルターをクリア';

  @override
  String sessionsSelected(int count) {
    return '$count 件選択';
  }

  @override
  String get actionCompare => 'グラフで比較';

  @override
  String get filterSearchHint => '名前やメモを検索';

  @override
  String get filterHasGaps => '欠落あり';

  @override
  String get sortNewest => '新しい順';

  @override
  String get sortOldest => '古い順';

  @override
  String get sortLongest => '長い順';

  @override
  String get groupDay => '日ごと';

  @override
  String get groupWeek => '週ごと';

  @override
  String get groupNone => 'グループなし';

  @override
  String get modeFree => 'フリー';

  @override
  String get modeDrill => '突きドリル';

  @override
  String get modeFollow => '軌道をなぞる';

  @override
  String weekOf(String date) {
    return '$date の週';
  }

  @override
  String get sessionUnnamed => '名称未設定';

  @override
  String get sessionFlagGaps => '欠落';

  @override
  String get sessionFlagInterrupted => '中断';

  @override
  String get sessionFlagImported => '読込済み';

  @override
  String get sessionDeleted => 'セッションを削除しました';

  @override
  String get tabOverview => '概要';

  @override
  String get tabReplay => '再生';

  @override
  String get tabChart => 'グラフ';

  @override
  String get tabTiming => 'タイミング';

  @override
  String get tabLineage => '系譜';

  @override
  String get detailName => '名前';

  @override
  String get detailNotes => 'メモ';

  @override
  String get detailDate => '日付';

  @override
  String get detailDuration => '長さ';

  @override
  String get detailMode => 'モード';

  @override
  String get detailAccuracy => '精度';

  @override
  String get detailNoScore => 'スコアなし';

  @override
  String get detailFirmware => 'ファームウェア';

  @override
  String get detailReferenceMissing => '参照元はこの端末にありません';

  @override
  String get detailApproximate => 'メタデータなしで読み込まれたため、再生は近似です。';

  @override
  String get settingsTitle => '設定';

  @override
  String get settingsSearchHint => '設定を検索';

  @override
  String get settingsNoMatch => '一致する設定がありません';

  @override
  String get sectionTraining => 'トレーニング';

  @override
  String get sectionStick => 'スティック';

  @override
  String get sectionAudio => 'オーディオ';

  @override
  String get sectionDisplay => '表示';

  @override
  String get sectionUnits => '単位';

  @override
  String get sectionCharts => 'グラフ';

  @override
  String get sectionLanguage => '言語';

  @override
  String get sectionData => 'データ';

  @override
  String get settingMargin => '標準の精度';

  @override
  String get settingMarginHelp => '上達に合わせて許容誤差を小さくします。';

  @override
  String accuracyValue(int percent, String degrees) {
    return '$percent %（±$degrees°）';
  }

  @override
  String get settingCueVolume => '合図の音量';

  @override
  String get settingCuePitch => '合図の高さ';

  @override
  String get settingMinCue => '合図の最短間隔';

  @override
  String get settingAutoReconnect => '自動で再接続';

  @override
  String get settingAutoReconnectHelp =>
      '記憶したスティックに再接続します。記録が自動で再開されることはありません。';

  @override
  String get settingBattery => '電池残量の警告レベル';

  @override
  String get settingMagAssist => '磁気センサーの補助';

  @override
  String get settingMagSensitivity => '磁気の乱れの感度';

  @override
  String get settingAutoZero => '自動ゼロ設定';

  @override
  String get settingAutoZeroHelp => 'クリックを待たず、約2秒静止すると自動でゼロにします。';

  @override
  String get settingLongPress => '長押しの時間';

  @override
  String get settingClipVolume => '警告音声の音量';

  @override
  String get settingTheme => 'テーマ';

  @override
  String get settingKeepAwake => 'ライブ中は画面を消さない';

  @override
  String get settingReduceMotion => '動きを減らす';

  @override
  String get setting3dDetail => '3D の詳細度';

  @override
  String get settingAngles => '角度';

  @override
  String get settingAccel => '加速度';

  @override
  String get settingRate => '角速度';

  @override
  String get settingField => '磁場';

  @override
  String get settingTipsMode => '既定の先端表示';

  @override
  String get settingFrame => '合成値の既定の座標系';

  @override
  String get settingLanguage => 'アプリと音声の言語';

  @override
  String get settingExportFormat => '既定の書き出し形式';

  @override
  String get settingResetSettings => '設定を初期値に戻す';

  @override
  String get settingClearUiState => '記憶した画面とフィルターを消去';

  @override
  String get settingDeleteAll => 'すべてのデータを削除';

  @override
  String get settingDeleteAllHelp => 'この端末からすべてのセッションとプリセットを削除します。元に戻せません。';

  @override
  String get settingDeleteAllConfirm => 'すべてのセッションとプリセットを削除しますか？';

  @override
  String get settingsResetDone => '設定を初期化しました';

  @override
  String get settingsClearedDone => '記憶した画面を消去しました';

  @override
  String get storageUsage => '使用中のストレージ';

  @override
  String storageSessions(int count) {
    return '$count 件のセッション';
  }

  @override
  String get choiceSystem => 'システム';

  @override
  String get choiceOn => 'オン';

  @override
  String get choiceOff => 'オフ';

  @override
  String get choiceAuto => '自動';

  @override
  String get choiceLight => 'ライト';

  @override
  String get choiceDark => 'ダーク';

  @override
  String get choiceLow => '低';

  @override
  String get choiceMedium => '中';

  @override
  String get choiceHigh => '高';

  @override
  String get choiceCombined => '合成';

  @override
  String get choiceSeparate => '個別';

  @override
  String get choiceBoth => '両方';

  @override
  String get choiceRoom => '部屋';

  @override
  String get choiceBody => 'スティック';

  @override
  String get choiceZip => 'メタデータ付き ZIP';

  @override
  String get choiceCsv => 'CSV のみ';

  @override
  String get choiceEnglish => 'English';

  @override
  String get choiceFinnish => 'Suomi';

  @override
  String get choiceJapanese => '日本語';

  @override
  String get unitDegrees => '°（度）';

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
  String get unitGauss => 'ガウス';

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
  String get aboutTitle => 'このアプリについて';

  @override
  String get aboutAppVersion => 'アプリのバージョン';

  @override
  String get aboutCoreVersion => 'Rust コア';

  @override
  String get aboutProtocol => '通信プロトコル';

  @override
  String get aboutCoreUnavailable => '未読み込み';

  @override
  String get aboutStorageDevice => 'セッションはこの端末にのみ保存されます。';

  @override
  String get aboutStorageBrowser => 'セッションはこのブラウザにのみ保存されます。';

  @override
  String get aboutLicenses => 'ライセンス';

  @override
  String get aboutSource => 'ソースコード';

  @override
  String get helpTitle => 'ヘルプと用語集';

  @override
  String get helpShomen => '正面';

  @override
  String get helpShomenBody => '道場の正面の壁。部屋の前方向を決めます。';

  @override
  String get helpFloorZero => '床ゼロ';

  @override
  String get helpFloorZeroBody => 'スティックを床に置き、赤い先端を正面に向け、ボタンを上にして行う一度きりの校正。';

  @override
  String get helpSessionZero => 'セッションゼロ';

  @override
  String get helpSessionZeroBody => '各セッションの最初に行う短いゼロ設定。練習場所での向きを 0 にします。';

  @override
  String get helpHeadingHold => '方位の保持';

  @override
  String get helpHeadingHoldBody => '磁気センサーが向きをゆるやかに補正し、ずれを防ぎます。傾きは変えません。';

  @override
  String get helpMagCal => '磁気校正';

  @override
  String get helpMagCalBody => 'スティックをあらゆる向きに振ることで、スティック自身の磁気のかたよりを取り除きます。';

  @override
  String get helpRedBlue => '赤側と青側';

  @override
  String get helpRedBlueBody => '床ゼロの姿勢では、赤が正面を、青が自分を向きます。';

  @override
  String get helpAccuracy => '精度';

  @override
  String get helpAccuracyBody =>
      '精度は 100 % から許容誤差を引いた値です。45° の 20 %（9°）の許容誤差は精度 80 % と表示されます。';

  @override
  String get welcomeTitle => 'ようこそ';

  @override
  String stepOf(int current, int total) {
    return 'ステップ $current/$total';
  }

  @override
  String get welcomeWhatTitle => 'センサー付きの棒で練習';

  @override
  String get welcomeWhatBody =>
      '白樽は棒の動きを測り、3D で再生し、突きの角度を音でコーチします。スマホを見る必要はありません。';

  @override
  String get welcomePermTitle => '権限が必要な理由';

  @override
  String get welcomePermBody =>
      'Bluetooth はスティックの検索と通信に使います。通知は、他の人がスマホを持っているときにスティックからアプリへ呼び戻すために使います。この説明のあとに、システムの確認が表示されます。';

  @override
  String get welcomeConnectTitle => 'スティックを接続';

  @override
  String get welcomeConnectBody => 'ボタンを押してスティックの電源を入れ、「スティック」タブから接続します。';

  @override
  String get welcomeFloorTitle => '床ゼロ';

  @override
  String get welcomeFloorBody =>
      '正面を向いて立ち、スティックをボタンを上にして、赤い先端を正面に向けて床に置き、じっとしてください。';

  @override
  String get welcomeDoneTitle => '準備完了';

  @override
  String get welcomeDoneBody =>
      'セッションはこの端末に保存されます。各ステップは、あとで「スティック」タブから繰り返せます。';

  @override
  String get welcomeWebTitle => 'ブラウザビューア';

  @override
  String get welcomeWebBody =>
      'このバージョンでは記録の閲覧と比較ができます。スマホアプリから書き出した CSV または ZIP を読み込んでください。データはこのブラウザ内に残ります。';

  @override
  String recordingBarLabel(String time) {
    return '記録中 $time';
  }

  @override
  String get importIntro =>
      'ZIP、または CSV とそのメタデータファイル（…_meta.json）を選んでください。データはこの端末内にのみ保存されます。';

  @override
  String get importChoose => 'ファイルを選択';

  @override
  String get importDrop => 'ここにファイルをドロップ';

  @override
  String get importWorking => 'ファイルを読み込み中…';

  @override
  String get importAdded => '読み込みました';

  @override
  String get importAlready => 'すでにこの端末にあります';

  @override
  String get importFailed => '読み込めませんでした';

  @override
  String importFailedLine(int line, String message) {
    return '$line 行目: $message';
  }

  @override
  String get importApproximate => 'メタデータがないため、再生は近似です。';

  @override
  String get importV1 => '磁気センサーのデータがない旧形式です。ジャイロのみ。';

  @override
  String get importOpen => '開く';

  @override
  String get importMore => 'さらに読み込む';

  @override
  String get importMetaAlone => 'メタデータファイルには、対応する CSV ファイルが必要です。';

  @override
  String get exportDone => '書き出しを保存しました';

  @override
  String get exportFailed => 'このセッションを書き出せませんでした';

  @override
  String get exportZip => 'メタデータ付き ZIP';

  @override
  String get exportCsv => 'CSV のみ';

  @override
  String get exportCsvMetaNote => 'メタデータファイルは CSV の隣に保存されます。';

  @override
  String get replayPlay => '再生';

  @override
  String get replayPause => '一時停止';

  @override
  String replayTime(String current, String total) {
    return '$current / $total';
  }

  @override
  String get replayCamera => 'カメラ';

  @override
  String get replayCameraFront => '正面';

  @override
  String get replayCameraUser => '背後';

  @override
  String get replayCameraSide => '側面';

  @override
  String get replayCameraTop => '上から';

  @override
  String get replayCameraFree => '自由';

  @override
  String get replayApproxTrail => '先端の軌跡（近似）';

  @override
  String replayPoseLabel(String elevation, String azimuth, String roll) {
    return 'スティックの姿勢: 仰角 $elevation、方位 $azimuth、ロール $roll';
  }

  @override
  String get replayNoPose => 'この時点の姿勢はありません（データの欠落）。';

  @override
  String get replayNoData => 'このセッションには使える動きのデータがありません。';

  @override
  String get replayElevation => '仰角';

  @override
  String get replayAzimuth => '方位';

  @override
  String get replayRoll => 'ロール';

  @override
  String get replayErrXY => '左右の誤差';

  @override
  String get replayErrXZ => '上下の誤差';

  @override
  String get replayErrYZ => 'ひねりの誤差';

  @override
  String get replayHeading => '向き';

  @override
  String get replayHeadingMag => '磁場で保持';

  @override
  String get replayHeadingGyro => 'ジャイロのみ';

  @override
  String get chartsEmptyTitle => 'グラフにするセッションを選択';

  @override
  String get chartsEmptyMessage =>
      '一覧から 1〜4 件のセッションを選んで「比較」を押すか、セッションの「グラフ」タブを開いてください。';

  @override
  String get chartsSessions => 'セッション';

  @override
  String get chartsAddSession => 'セッションを追加';

  @override
  String chartsRemoveSession(String name) {
    return '$name を外す';
  }

  @override
  String get chartsSeries => '系列';

  @override
  String get chartsPickerTitle => '系列を選択';

  @override
  String get chartsEnd => '側';

  @override
  String get chartsQuantity => '量';

  @override
  String get chartsAxis => '軸';

  @override
  String get endStick => 'スティック（合成）';

  @override
  String get combinedName => '合成';

  @override
  String get qAccelRaw => '加速度センサー（生）';

  @override
  String get qGyroRaw => 'ジャイロ（生）';

  @override
  String get qMagRaw => '磁気センサー（生）';

  @override
  String get qAccelSi => '加速度';

  @override
  String get qGyroSi => '角速度';

  @override
  String get qMagSi => '磁場';

  @override
  String get qLinAccel => '動き（重力除去）';

  @override
  String get qAngAccel => '角加速度';

  @override
  String get qTipSpeed => '先端の速さ';

  @override
  String get qTipDisagreement => '両端のジャイロ差';

  @override
  String get qMagDisagreement => '磁気センサー差';

  @override
  String get qMagDip => '磁場の伏角';

  @override
  String get qMagTrust => '磁場の信頼度';

  @override
  String get qYawSigma => '向きの不確かさ';

  @override
  String get qOrientation => '姿勢';

  @override
  String get qPlaneErr => '平面誤差';

  @override
  String get qAccuracy => '精度';

  @override
  String get axisX => 'X';

  @override
  String get axisY => 'Y';

  @override
  String get axisZ => 'Z';

  @override
  String get axisMag => '大きさ';

  @override
  String get axisRoll => 'ロール';

  @override
  String get axisPitch => 'ピッチ';

  @override
  String get axisYaw => 'ヨー';

  @override
  String get axisXY => '左右 (XY)';

  @override
  String get axisXZ => '上下 (XZ)';

  @override
  String get axisYZ => 'ひねり (YZ)';

  @override
  String get tipsLabel => '先端';

  @override
  String get tipsSeparate => '個別';

  @override
  String get tipsCombined => '合成';

  @override
  String get tipsBoth => '両方';

  @override
  String get frameLabel => '座標系';

  @override
  String get frameRoom => '部屋';

  @override
  String get frameBody => 'スティック';

  @override
  String get chartsXAxis => 'X 軸';

  @override
  String get chartsXTime => '時間 (秒)';

  @override
  String get chartsLimitTraces => '一度に表示できる線は最大 8 本です。';

  @override
  String get chartsLimitUnits => '1 つのグラフに表示できる単位は 2 種類までです。';

  @override
  String get chartsLimitSessions => '重ねられるセッションは最大 4 件です。';

  @override
  String get chartsRawHidden => '生の値はセンサーごとのため、「合成」では表示されません。';

  @override
  String get chartsDataTable => 'データ表';

  @override
  String get chartsTableSeries => '系列';

  @override
  String get chartsTableNow => 'カーソル位置';

  @override
  String get chartsTableMin => '最小';

  @override
  String get chartsTableMax => '最大';

  @override
  String get chartsTableMean => '平均';

  @override
  String chartsSummary(int count, String details) {
    return '$count 系列。$details';
  }

  @override
  String chartsSummaryItem(String name, String min, String max, String mean) {
    return '$name: 最小 $min、最大 $max、平均 $mean。';
  }

  @override
  String chartsTraceName(String session, String series) {
    return '$session · $series';
  }

  @override
  String get chartsNoData => 'この範囲にデータはありません。';

  @override
  String get chartsResetZoom => '全体を表示';

  @override
  String chartsOffset(String name) {
    return '$name の時間オフセット';
  }

  @override
  String get chartsSavePreset => 'プリセットとして保存';

  @override
  String get chartsPresets => 'プリセット';

  @override
  String get chartsPresetName => 'プリセット名';

  @override
  String get chartsPresetSaved => 'プリセットを保存しました';

  @override
  String get chartsPresetNotFound => 'このプリセットはこの端末にありません。';

  @override
  String get chartsLegendGap => '斜線: データの欠落';

  @override
  String get chartsLegendClipped => '点線: センサーが上限';

  @override
  String get chartsError => 'これらの系列を読み込めませんでした。';

  @override
  String get chartsRangeLabel => '表示範囲';

  @override
  String chartsCursorAt(String time) {
    return 'カーソル位置 $time';
  }

  @override
  String get chartsOptions => 'オプション';
}
