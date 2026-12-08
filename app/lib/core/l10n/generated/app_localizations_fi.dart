// ignore: unused_import
import 'package:intl/intl.dart' as intl;

import 'app_localizations.dart';

// ignore_for_file: type=lint

/// The translations for Finnish (`fi`).
class AppLocalizationsFi extends AppLocalizations {
  AppLocalizationsFi([String locale = 'fi']) : super(locale);

  @override
  String get appTitle => 'Shirotaru';

  @override
  String get navLive => 'Suora';

  @override
  String get navSessions => 'Harjoitukset';

  @override
  String get navCharts => 'Kaaviot';

  @override
  String get navStick => 'Sauva';

  @override
  String get navSettings => 'Asetukset';

  @override
  String get endRedName => 'Punainen pää';

  @override
  String get endBlueName => 'Sininen pää';

  @override
  String get endRedLetter => 'P';

  @override
  String get endBlueLetter => 'S';

  @override
  String get statusConnected => 'Sauva yhdistetty';

  @override
  String get actionStop => 'Pysäytä';

  @override
  String get statusNotConnected => 'Sauvaa ei ole yhdistetty';

  @override
  String get actionCopyLink => 'Kopioi linkki';

  @override
  String get linkCopied => 'Linkki kopioitu';

  @override
  String get actionDelete => 'Poista';

  @override
  String get actionExport => 'Vie';

  @override
  String get actionImport => 'Tuo';

  @override
  String get actionCancel => 'Peruuta';

  @override
  String get actionUndo => 'Kumoa';

  @override
  String get actionBack => 'Takaisin';

  @override
  String get actionNext => 'Seuraava';

  @override
  String get actionSkip => 'Ohita';

  @override
  String get actionDone => 'Valmis';

  @override
  String get actionClear => 'Tyhjennä';

  @override
  String get actionRetry => 'Yritä uudelleen';

  @override
  String get actionConfirmDelete => 'Poista kaikki';

  @override
  String get loading => 'Ladataan…';

  @override
  String get errorGenericTitle => 'Jokin meni pieleen';

  @override
  String get errorGenericMessage =>
      'Yritä uudelleen. Jos virhe toistuu, kopioi diagnostiikka Sauva-näkymästä.';

  @override
  String get notFoundTitle => 'Sivua ei löydy';

  @override
  String get notFoundMessage => 'Tämä osoite ei johda mihinkään Shirotarussa.';

  @override
  String get notFoundAction => 'Palaa alkuun';

  @override
  String get notOnDeviceTitle => 'Ei tällä laitteella';

  @override
  String get notOnDeviceMessage =>
      'Tätä harjoitusta ei ole tallennettu tänne. Avaa se tuomalla sen tiedosto.';

  @override
  String get notOnWebTitle => 'Ei saatavilla selaimessa';

  @override
  String get notOnWebMessage =>
      'Suora harjoittelu ja sauvanäkymä vaativat puhelinsovelluksen. Selainversio katselee ja vertailee tallennettuja harjoituksia.';

  @override
  String get comingNextTitle => 'Tulossa seuraavaksi';

  @override
  String get comingNextMessage =>
      'Tätä näkymää ei ole vielä rakennettu, mutta sen osoite toimii ja muistetaan jo.';

  @override
  String get liveTitle => 'Suora harjoitus';

  @override
  String get drillsTitle => 'Harjoituspohjat';

  @override
  String get chartsTitle => 'Kaaviot';

  @override
  String get stickTitle => 'Sauva';

  @override
  String get zeroTitle => 'Nollaus';

  @override
  String get floorZeroTitle => 'Lattianollan kalibrointi';

  @override
  String get magCalTitle => 'Magneettinen kalibrointi';

  @override
  String get diagnosticsTitle => 'Diagnostiikka';

  @override
  String get importTitle => 'Tuo harjoituksia';

  @override
  String get sessionsTitle => 'Harjoitukset';

  @override
  String get sessionsEmptyMobileTitle => 'Tallenna ensimmäinen harjoitus';

  @override
  String get sessionsEmptyMobileMessage =>
      'Yhdistä sauva ja tallenna. Harjoitukset tallennetaan vain tälle laitteelle.';

  @override
  String get sessionsEmptyMobileAction => 'Siirry suoraan harjoitukseen';

  @override
  String get sessionsEmptyWebTitle => 'Tuo CSV tai ZIP';

  @override
  String get sessionsEmptyWebMessage =>
      'Tuodut harjoitukset pysyvät tässä selaimessa eivätkä lähde sieltä.';

  @override
  String get sessionsEmptyFilteredTitle => 'Mikään harjoitus ei täsmää';

  @override
  String get sessionsEmptyFilteredMessage => 'Muuta tai tyhjennä suodattimet.';

  @override
  String get sessionsClearFilters => 'Tyhjennä suodattimet';

  @override
  String sessionsSelected(int count) {
    return '$count valittu';
  }

  @override
  String get actionCompare => 'Vertaile kaavioissa';

  @override
  String get filterSearchHint => 'Hae nimestä tai muistiinpanoista';

  @override
  String get filterHasGaps => 'Sisältää aukkoja';

  @override
  String get sortNewest => 'Uusin ensin';

  @override
  String get sortOldest => 'Vanhin ensin';

  @override
  String get sortLongest => 'Pisin ensin';

  @override
  String get groupDay => 'Päivittäin';

  @override
  String get groupWeek => 'Viikoittain';

  @override
  String get groupNone => 'Ei ryhmittelyä';

  @override
  String get modeFree => 'Vapaa';

  @override
  String get modeDrill => 'Työntöharjoite';

  @override
  String get modeFollow => 'Seuraa reittiä';

  @override
  String weekOf(String date) {
    return 'Viikko $date';
  }

  @override
  String get sessionUnnamed => 'Nimetön harjoitus';

  @override
  String get sessionFlagGaps => 'Aukkoja';

  @override
  String get sessionFlagInterrupted => 'Keskeytynyt';

  @override
  String get sessionFlagImported => 'Tuotu';

  @override
  String get sessionDeleted => 'Harjoitus poistettu';

  @override
  String get tabOverview => 'Yleiskuva';

  @override
  String get tabReplay => 'Toisto';

  @override
  String get tabChart => 'Kaavio';

  @override
  String get tabTiming => 'Ajoitus';

  @override
  String get tabLineage => 'Sukupuu';

  @override
  String get detailName => 'Nimi';

  @override
  String get detailNotes => 'Muistiinpanot';

  @override
  String get detailDate => 'Päivämäärä';

  @override
  String get detailDuration => 'Kesto';

  @override
  String get detailMode => 'Tila';

  @override
  String get detailAccuracy => 'Tarkkuus';

  @override
  String get detailNoScore => 'Ei vielä pisteitä';

  @override
  String get detailFirmware => 'Laiteohjelmisto';

  @override
  String get detailReferenceMissing => 'Vertailu ei ole tällä laitteella';

  @override
  String get detailApproximate =>
      'Tuotu ilman metatietoja: toisto on likimääräinen.';

  @override
  String get settingsTitle => 'Asetukset';

  @override
  String get settingsSearchHint => 'Hae asetuksista';

  @override
  String get settingsNoMatch => 'Mikään asetus ei täsmää';

  @override
  String get sectionTraining => 'Harjoittelu';

  @override
  String get sectionStick => 'Sauva';

  @override
  String get sectionAudio => 'Ääni';

  @override
  String get sectionDisplay => 'Näyttö';

  @override
  String get sectionUnits => 'Yksiköt';

  @override
  String get sectionCharts => 'Kaaviot';

  @override
  String get sectionLanguage => 'Kieli';

  @override
  String get sectionData => 'Tiedot';

  @override
  String get settingMargin => 'Oletustarkkuus';

  @override
  String get settingMarginHelp =>
      'Pienennä sallittua virhettä, kun taitosi paranevat.';

  @override
  String accuracyValue(int percent, String degrees) {
    return '$percent % (±$degrees°)';
  }

  @override
  String get settingCueVolume => 'Merkkiäänen voimakkuus';

  @override
  String get settingCuePitch => 'Merkkiäänen korkeus';

  @override
  String get settingMinCue => 'Lyhin merkkiäänen väli';

  @override
  String get settingAutoReconnect => 'Yhdistä automaattisesti uudelleen';

  @override
  String get settingAutoReconnectHelp =>
      'Yhdistää muistettuun sauvaan. Tallennusta ei jatketa itsestään.';

  @override
  String get settingBattery => 'Akun varoitusraja';

  @override
  String get settingMagAssist => 'Magnetometrin apu';

  @override
  String get settingMagSensitivity => 'Magneettihäiriön herkkyys';

  @override
  String get settingAutoZero => 'Automaattinen nollaus';

  @override
  String get settingAutoZeroHelp =>
      'Nollaa noin 2 sekunnin liikkumattomuuden jälkeen napsautusta odottamatta.';

  @override
  String get settingLongPress => 'Pitkän painalluksen raja';

  @override
  String get settingClipVolume => 'Varoitusäänten voimakkuus';

  @override
  String get settingTheme => 'Teema';

  @override
  String get settingKeepAwake => 'Pidä näyttö päällä suorassa harjoituksessa';

  @override
  String get settingReduceMotion => 'Vähennä liikettä';

  @override
  String get setting3dDetail => '3D-yksityiskohdat';

  @override
  String get settingAngles => 'Kulmat';

  @override
  String get settingAccel => 'Kiihtyvyys';

  @override
  String get settingRate => 'Kulmanopeus';

  @override
  String get settingField => 'Magneettikenttä';

  @override
  String get settingTipsMode => 'Oletusarvoinen päiden tila';

  @override
  String get settingFrame => 'Yhdistettyjen arvojen oletuskehys';

  @override
  String get settingLanguage => 'Sovelluksen ja äänten kieli';

  @override
  String get settingExportFormat => 'Oletusarvoinen vientimuoto';

  @override
  String get settingResetSettings => 'Palauta asetukset oletuksiin';

  @override
  String get settingClearUiState => 'Tyhjennä muistetut näkymät ja suodattimet';

  @override
  String get settingDeleteAll => 'Poista kaikki tiedot';

  @override
  String get settingDeleteAllHelp =>
      'Poistaa kaikki harjoitukset ja pohjat tältä laitteelta. Toimintoa ei voi kumota.';

  @override
  String get settingDeleteAllConfirm =>
      'Poistetaanko kaikki harjoitukset ja pohjat?';

  @override
  String get settingsResetDone => 'Asetukset palautettu';

  @override
  String get settingsClearedDone => 'Muistetut näkymät tyhjennetty';

  @override
  String get storageUsage => 'Käytetty tila';

  @override
  String storageSessions(int count) {
    return '$count harjoitusta';
  }

  @override
  String get choiceSystem => 'Järjestelmä';

  @override
  String get choiceOn => 'Päällä';

  @override
  String get choiceOff => 'Pois';

  @override
  String get choiceAuto => 'Automaattinen';

  @override
  String get choiceLight => 'Vaalea';

  @override
  String get choiceDark => 'Tumma';

  @override
  String get choiceLow => 'Matala';

  @override
  String get choiceMedium => 'Keskitaso';

  @override
  String get choiceHigh => 'Korkea';

  @override
  String get choiceCombined => 'Yhdistetty';

  @override
  String get choiceSeparate => 'Erilliset';

  @override
  String get choiceBoth => 'Molemmat';

  @override
  String get choiceRoom => 'Huone';

  @override
  String get choiceBody => 'Sauva';

  @override
  String get choiceZip => 'ZIP ja metatiedot';

  @override
  String get choiceCsv => 'Pelkkä CSV';

  @override
  String get choiceEnglish => 'English';

  @override
  String get choiceFinnish => 'Suomi';

  @override
  String get choiceJapanese => '日本語';

  @override
  String get unitDegrees => '° (astetta)';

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
  String get aboutTitle => 'Tietoja';

  @override
  String get aboutAppVersion => 'Sovelluksen versio';

  @override
  String get aboutCoreVersion => 'Rust-ydin';

  @override
  String get aboutProtocol => 'Tiedonsiirtoprotokolla';

  @override
  String get aboutCoreUnavailable => 'Ei ladattu';

  @override
  String get aboutStorageDevice =>
      'Harjoituksesi tallennetaan vain tälle laitteelle.';

  @override
  String get aboutStorageBrowser =>
      'Harjoituksesi tallennetaan vain tähän selaimeen.';

  @override
  String get aboutLicenses => 'Lisenssit';

  @override
  String get aboutSource => 'Lähdekoodi';

  @override
  String get helpTitle => 'Ohje ja sanasto';

  @override
  String get helpShomen => 'Shomen';

  @override
  String get helpShomenBody =>
      'Dojon etuseinä. Se määrittää huoneen eteen-suunnan.';

  @override
  String get helpFloorZero => 'Lattianolla';

  @override
  String get helpFloorZeroBody =>
      'Kertakalibrointi sauva lattialla, punainen kärki kohti shomenia ja painike ylöspäin.';

  @override
  String get helpSessionZero => 'Istunnon nollaus';

  @override
  String get helpSessionZeroBody =>
      'Lyhyt nollaus jokaisen harjoituksen alussa. Se asettaa suunnan nollaksi harjoituspaikassasi.';

  @override
  String get helpHeadingHold => 'Suunnan pito';

  @override
  String get helpHeadingHoldBody =>
      'Magnetometrit korjaavat suuntaa hellästi, jotta se ei ajelehdi. Ne eivät muuta kallistusta.';

  @override
  String get helpMagCal => 'Magneettinen kalibrointi';

  @override
  String get helpMagCalBody =>
      'Kun sauvaa heilutetaan kaikkiin asentoihin, sovellus voi poistaa sauvan oman magneettisen vinouman.';

  @override
  String get helpRedBlue => 'Punainen ja sininen pää';

  @override
  String get helpRedBlueBody =>
      'Lattianolla-asennossa punainen osoittaa shomeniin ja sininen sinuun päin.';

  @override
  String get helpAccuracy => 'Tarkkuus';

  @override
  String get helpAccuracyBody =>
      'Tarkkuus on 100 % miinus sallittu virhe. 45 asteen 20 %:n marginaali (9°) näytetään tarkkuutena 80 %.';

  @override
  String get welcomeTitle => 'Tervetuloa';

  @override
  String stepOf(int current, int total) {
    return 'Vaihe $current/$total';
  }

  @override
  String get welcomeWhatTitle => 'Harjoittele anturisauvalla';

  @override
  String get welcomeWhatBody =>
      'Shirotaru mittaa, miten liikutat bo-sauvaa, toistaa liikkeen 3D:nä ja ohjaa työntökulmia äänellä, jolloin sinun ei tarvitse katsoa puhelinta.';

  @override
  String get welcomePermTitle => 'Miksi sovellus pyytää lupia';

  @override
  String get welcomePermBody =>
      'Bluetooth löytää sauvan ja keskustelee sen kanssa. Ilmoitukset antavat sauvan kutsua sinut takaisin sovellukseen, kun joku muu pitelee puhelinta. Järjestelmän kehotteet näytetään tämän selityksen jälkeen.';

  @override
  String get welcomeConnectTitle => 'Yhdistä sauva';

  @override
  String get welcomeConnectBody =>
      'Kytke sauva päälle painamalla sen painiketta ja yhdistä se Sauva-välilehdellä.';

  @override
  String get welcomeFloorTitle => 'Lattianolla';

  @override
  String get welcomeFloorBody =>
      'Seiso shomeniin päin. Aseta sauva tasaisesti lattialle eteesi painike ylöspäin, punainen kärki kohti shomenia, ja pysy paikallasi.';

  @override
  String get welcomeDoneTitle => 'Olet valmis';

  @override
  String get welcomeDoneBody =>
      'Harjoituksesi pysyvät tällä laitteella. Voit toistaa minkä tahansa vaiheen myöhemmin Sauva-välilehdellä.';

  @override
  String get welcomeWebTitle => 'Selainkatselin';

  @override
  String get welcomeWebBody =>
      'Tämä versio katselee ja vertailee tallennettuja harjoituksia. Tuo puhelinsovelluksesta viety CSV tai ZIP; se pysyy tässä selaimessa.';

  @override
  String recordingBarLabel(String time) {
    return 'Tallennus $time';
  }

  @override
  String get importIntro =>
      'Valitse ZIP tai CSV yhdessä sen metatiedoston (…_meta.json) kanssa. Kaikki pysyy tällä laitteella.';

  @override
  String get importChoose => 'Valitse tiedostot';

  @override
  String get importDrop => 'Pudota tiedostot tähän';

  @override
  String get importWorking => 'Luetaan tiedostoja…';

  @override
  String get importAdded => 'Tuotu';

  @override
  String get importAlready => 'On jo tällä laitteella';

  @override
  String get importFailed => 'Tuonti epäonnistui';

  @override
  String importFailedLine(int line, String message) {
    return 'Rivi $line: $message';
  }

  @override
  String get importApproximate => 'Ei metatietoja: toisto on likimääräinen.';

  @override
  String get importV1 => 'Vanha muoto ilman magnetometritietoja: vain gyro.';

  @override
  String get importOpen => 'Avaa';

  @override
  String get importMore => 'Tuo lisää';

  @override
  String get importMetaAlone =>
      'Metatiedosto tarvitsee viereensä CSV-tiedoston.';

  @override
  String get exportDone => 'Vienti tallennettu';

  @override
  String get exportFailed => 'Tämän harjoituksen vienti epäonnistui';

  @override
  String get exportZip => 'ZIP ja metatiedot';

  @override
  String get exportCsv => 'Pelkkä CSV';

  @override
  String get exportCsvMetaNote => 'Metatiedosto tallennetaan CSV:n viereen.';

  @override
  String get replayPlay => 'Toista';

  @override
  String get replayPause => 'Tauko';

  @override
  String replayTime(String current, String total) {
    return '$current / $total';
  }

  @override
  String get replayCamera => 'Kamera';

  @override
  String get replayCameraFront => 'Edestä';

  @override
  String get replayCameraUser => 'Takaa';

  @override
  String get replayCameraSide => 'Sivulta';

  @override
  String get replayCameraTop => 'Ylhäältä';

  @override
  String get replayCameraFree => 'Vapaa';

  @override
  String get replayApproxTrail => 'Likimääräinen kärjen reitti';

  @override
  String replayPoseLabel(String elevation, String azimuth, String roll) {
    return 'Sauvan asento: korkeuskulma $elevation, suuntakulma $azimuth, kierto $roll';
  }

  @override
  String get replayNoPose => 'Ei asentoa tällä hetkellä (aukko tiedoissa).';

  @override
  String get replayNoData =>
      'Tässä harjoituksessa ei ole käyttökelpoista liiketietoa.';

  @override
  String get replayElevation => 'Korkeuskulma';

  @override
  String get replayAzimuth => 'Suuntakulma';

  @override
  String get replayRoll => 'Kierto';

  @override
  String get replayErrXY => 'Sivuvirhe';

  @override
  String get replayErrXZ => 'Korkeusvirhe';

  @override
  String get replayErrYZ => 'Kiertovirhe';

  @override
  String get replayHeading => 'Suunta';

  @override
  String get replayHeadingMag => 'Magneettikentän pitämä';

  @override
  String get replayHeadingGyro => 'Vain gyro';

  @override
  String get chartsEmptyTitle => 'Valitse kaavioitavat harjoitukset';

  @override
  String get chartsEmptyMessage =>
      'Valitse listasta yhdestä neljään harjoitusta ja paina Vertaile, tai avaa harjoitus ja sen Kaavio-välilehti.';

  @override
  String get chartsSessions => 'Harjoitukset';

  @override
  String get chartsAddSession => 'Lisää harjoitus';

  @override
  String chartsRemoveSession(String name) {
    return 'Poista $name';
  }

  @override
  String get chartsSeries => 'Sarjat';

  @override
  String get chartsPickerTitle => 'Valitse sarjat';

  @override
  String get chartsEnd => 'Pää';

  @override
  String get chartsQuantity => 'Suure';

  @override
  String get chartsAxis => 'Akseli';

  @override
  String get endStick => 'Sauva (yhdistetty)';

  @override
  String get combinedName => 'yhdistetty';

  @override
  String get qAccelRaw => 'Kiihtyvyysanturi (laskuri)';

  @override
  String get qGyroRaw => 'Gyroskooppi (laskuri)';

  @override
  String get qMagRaw => 'Magnetometri (laskuri)';

  @override
  String get qAccelSi => 'Kiihtyvyys';

  @override
  String get qGyroSi => 'Kulmanopeus';

  @override
  String get qMagSi => 'Magneettikenttä';

  @override
  String get qLinAccel => 'Liike (painovoima poistettu)';

  @override
  String get qAngAccel => 'Kulmakiihtyvyys';

  @override
  String get qTipSpeed => 'Kärjen nopeus';

  @override
  String get qTipDisagreement => 'Kärkien gyroero';

  @override
  String get qMagDisagreement => 'Magnetometrien ero';

  @override
  String get qMagDip => 'Kentän kaltevuuskulma';

  @override
  String get qMagTrust => 'Magneettinen luotettavuus';

  @override
  String get qYawSigma => 'Suunnan epävarmuus';

  @override
  String get qOrientation => 'Asento';

  @override
  String get qPlaneErr => 'Tasovirhe';

  @override
  String get qAccuracy => 'Tarkkuus';

  @override
  String get axisX => 'X';

  @override
  String get axisY => 'Y';

  @override
  String get axisZ => 'Z';

  @override
  String get axisMag => 'suuruus';

  @override
  String get axisRoll => 'kierto';

  @override
  String get axisPitch => 'nousu';

  @override
  String get axisYaw => 'suunta';

  @override
  String get axisXY => 'sivu (XY)';

  @override
  String get axisXZ => 'korkeus (XZ)';

  @override
  String get axisYZ => 'kierto (YZ)';

  @override
  String get tipsLabel => 'Kärjet';

  @override
  String get tipsSeparate => 'Erikseen';

  @override
  String get tipsCombined => 'Yhdistetty';

  @override
  String get tipsBoth => 'Molemmat';

  @override
  String get frameLabel => 'Koordinaatisto';

  @override
  String get frameRoom => 'Huone';

  @override
  String get frameBody => 'Sauva';

  @override
  String get chartsXAxis => 'X-akseli';

  @override
  String get chartsXTime => 'Aika (s)';

  @override
  String get chartsLimitTraces => 'Enintään 8 käyrää voi näyttää kerralla.';

  @override
  String get chartsLimitUnits =>
      'Kaaviossa voi olla enintään kaksi eri yksikköä.';

  @override
  String get chartsLimitSessions =>
      'Enintään 4 harjoitusta voi päällekkäistää.';

  @override
  String get chartsRawHidden =>
      'Raakalaskurit ovat anturikohtaisia, joten Yhdistetty-tila piilottaa ne.';

  @override
  String get chartsDataTable => 'Taulukko';

  @override
  String get chartsTableSeries => 'Sarja';

  @override
  String get chartsTableNow => 'Kohdistimessa';

  @override
  String get chartsTableMin => 'Pienin';

  @override
  String get chartsTableMax => 'Suurin';

  @override
  String get chartsTableMean => 'Keskiarvo';

  @override
  String chartsSummary(int count, String details) {
    return '$count sarjaa. $details';
  }

  @override
  String chartsSummaryItem(String name, String min, String max, String mean) {
    return '$name: pienin $min, suurin $max, keskiarvo $mean.';
  }

  @override
  String chartsTraceName(String session, String series) {
    return '$session · $series';
  }

  @override
  String get chartsNoData => 'Ei tietoja tällä välillä.';

  @override
  String get chartsResetZoom => 'Näytä kaikki';

  @override
  String chartsOffset(String name) {
    return 'Aikasiirto $name';
  }

  @override
  String get chartsSavePreset => 'Tallenna esiasetuksena';

  @override
  String get chartsPresets => 'Esiasetukset';

  @override
  String get chartsPresetName => 'Esiasetuksen nimi';

  @override
  String get chartsPresetSaved => 'Esiasetus tallennettu';

  @override
  String get chartsPresetNotFound =>
      'Tätä esiasetusta ei ole tällä laitteella.';

  @override
  String get chartsLegendGap => 'Viivoitettu: aukko tiedoissa';

  @override
  String get chartsLegendClipped => 'Pisteviiva: anturi ylärajalla';

  @override
  String get chartsError => 'Näitä sarjoja ei voitu lukea.';

  @override
  String get chartsRangeLabel => 'Näkyvä väli';

  @override
  String chartsCursorAt(String time) {
    return 'Kohdistin kohdassa $time';
  }

  @override
  String get chartsOptions => 'Asetukset';
}
