import 'package:drift/drift.dart';

part 'database.g.dart';

/// Recorded or imported sessions (plan.md §7.2). Raw data lives in files, not here.
@TableIndex(name: 'sessions_deleted_started', columns: {#deletedAt, #startedAt})
@TableIndex(name: 'sessions_follows', columns: {#followsId})
@TableIndex(name: 'sessions_mode', columns: {#mode})
@TableIndex(name: 'sessions_reference_uuid', columns: {#referenceUuid})
class Sessions extends Table {
  /// UUID v4; part of every URL.
  TextColumn get id => text()();

  /// Reserved for profiles; always null now.
  TextColumn get ownerId => text().nullable()();

  /// User-visible name.
  TextColumn get name => text().withDefault(const Constant(''))();

  /// Notes.
  TextColumn get notes => text().withDefault(const Constant(''))();

  /// Start, milliseconds since the epoch.
  IntColumn get startedAt => integer()();

  /// Duration in milliseconds.
  IntColumn get durationMs => integer().withDefault(const Constant(0))();

  /// `free`, `drill` or `follow`.
  TextColumn get mode => text().withDefault(const Constant('free'))();

  /// The resolved local reference; cleared when it is deleted.
  TextColumn get followsId => text().nullable().references(
    Sessions,
    #id,
    onDelete: KeyAction.setNull,
  )();

  /// Frozen time warp of a follow-up.
  TextColumn get timingSnapshotJson => text().nullable()();

  /// Frozen scoring options of a follow-up.
  TextColumn get scoringSnapshotJson => text().nullable()();

  /// The calibration the session was recorded with.
  TextColumn get calibrationJson => text().withDefault(const Constant('{}'))();

  /// Gateway firmware.
  TextColumn get firmwareVersion => text().withDefault(const Constant(''))();

  /// `single` or `paired`.
  TextColumn get topology => text().withDefault(const Constant(''))();

  /// Number of gaps.
  IntColumn get gapCount => integer().withDefault(const Constant(0))();

  /// Recording ended without Stop.
  BoolColumn get interrupted => boolean().withDefault(const Constant(false))();

  /// When it was imported; null for own recordings.
  IntColumn get importedAt => integer().nullable()();

  /// Accuracy score for the list.
  RealColumn get accuracySummary => real().nullable()();

  /// Soft delete: hidden at once, purged after the undo window.
  IntColumn get deletedAt => integer().nullable()();

  /// UUID of the reference followed, even if it is not on this device.
  TextColumn get referenceUuid => text().nullable()();

  /// Saved scores and coverage.
  TextColumn get savedScoresJson => text().nullable()();

  /// Imported without metadata.
  BoolColumn get approximateReplay =>
      boolean().withDefault(const Constant(false))();

  /// File name in the file store: `<id>.sbo`, or `<id>.zip` / `<id>.csv`.
  TextColumn get rawFile => text().withDefault(const Constant(''))();

  @override
  Set<Column> get primaryKey => {id};
}

/// The next-session timing being edited.
class TimingDrafts extends Table {
  /// The session whose next attempt is timed.
  TextColumn get sessionId =>
      text().references(Sessions, #id, onDelete: KeyAction.cascade)();

  /// The warp as JSON.
  TextColumn get json => text()();

  /// Last edit, ms since the epoch.
  IntColumn get updatedAt => integer()();

  @override
  Set<Column> get primaryKey => {sessionId};
}

/// Named scoring presets of a reference session.
class MovementPresets extends Table {
  /// UUID v4.
  TextColumn get id => text()();

  /// The session the preset belongs to.
  TextColumn get referenceSessionId =>
      text().references(Sessions, #id, onDelete: KeyAction.cascade)();

  /// Name.
  TextColumn get name => text()();

  /// Options, beats and timing as JSON.
  TextColumn get json => text()();

  /// Schema of the JSON.
  IntColumn get schemaV => integer().withDefault(const Constant(1))();

  /// Last edit.
  IntColumn get updatedAt => integer()();

  @override
  Set<Column> get primaryKey => {id};
}

/// Saved chart workspaces.
class ChartPresets extends Table {
  /// UUID v4.
  TextColumn get id => text()();

  /// Name.
  TextColumn get name => text()();

  /// Series keys, X, alignment, tips mode and frame as JSON.
  TextColumn get json => text()();

  /// Schema of the JSON.
  IntColumn get schemaV => integer().withDefault(const Constant(1))();

  /// Last edit.
  IntColumn get updatedAt => integer()();

  @override
  Set<Column> get primaryKey => {id};
}

/// Thrust drill presets.
class DrillPresets extends Table {
  /// UUID v4.
  TextColumn get id => text()();

  /// Name.
  TextColumn get name => text()();

  /// Elevation above the horizontal, degrees.
  RealColumn get elevationDeg => real()();

  /// Azimuth from shomen, degrees.
  RealColumn get azimuthDeg => real()();

  /// Roll; null ignores the YZ plane.
  RealColumn get rollDeg => real().nullable()();

  /// Margin percentage.
  IntColumn get marginPct => integer().withDefault(const Constant(50))();

  /// Seeded on first run.
  BoolColumn get isStarter => boolean().withDefault(const Constant(false))();

  @override
  Set<Column> get primaryKey => {id};
}

/// Per-session and per-workspace view state.
class ViewStates extends Table {
  /// The session or workspace id.
  TextColumn get entityId => text()();

  /// The state as JSON.
  TextColumn get json => text()();

  /// Schema of the JSON.
  IntColumn get schemaV => integer().withDefault(const Constant(1))();

  /// Last change.
  IntColumn get updatedAt => integer()();

  @override
  Set<Column> get primaryKey => {entityId};
}

/// Calibration per stick.
class StickCalibrations extends Table {
  /// Stick id or bond.
  TextColumn get stickId => text()();

  /// Gyro offsets as JSON.
  TextColumn get gyroOffsetJson => text()();

  /// Per-end magnetic calibration as JSON.
  TextColumn get magCalJson => text()();

  /// Quality of the magnetic fit, 0–1.
  RealColumn get quality => real().withDefault(const Constant(0))();

  /// Last change.
  IntColumn get updatedAt => integer()();

  @override
  Set<Column> get primaryKey => {stickId};
}

/// Chunks of raw session files where no file system or OPFS is available.
class SessionBlobs extends Table {
  /// File name, as in `Sessions.rawFile`.
  TextColumn get fileName => text()();

  /// Position of the chunk.
  IntColumn get chunkIndex => integer()();

  /// The bytes.
  BlobColumn get bytes => blob()();

  @override
  Set<Column> get primaryKey => {fileName, chunkIndex};
}

/// How the sessions list is filtered and sorted (plan.md §15.3).
class SessionQuery {
  /// Creates a query.
  const SessionQuery({
    this.text = '',
    this.mode,
    this.from,
    this.to,
    this.minDurationS,
    this.hasGaps = false,
    this.lineageRootId,
    this.sort = SessionSort.newest,
  });

  /// Free text over name and notes.
  final String text;

  /// `free`, `drill` or `follow`.
  final String? mode;

  /// Earliest start.
  final DateTime? from;

  /// Latest start (inclusive, whole day).
  final DateTime? to;

  /// Shortest duration, seconds.
  final int? minDurationS;

  /// Only sessions with gaps.
  final bool hasGaps;

  /// Only the descendants of this session.
  final String? lineageRootId;

  /// Order.
  final SessionSort sort;
}

/// Sort orders of the sessions list.
enum SessionSort {
  /// Newest first.
  newest,

  /// Oldest first.
  oldest,

  /// Longest first.
  longest,

  /// Best accuracy first.
  accuracy,
}

/// Starter drill presets (C2): fixed ids so every device seeds the same rows.
const starterDrills = <(String, String, double, double)>[
  ('0a1f0000-0000-4000-8000-000000000001', 'Thrust at shomen', 0, 0),
  ('0a1f0000-0000-4000-8000-000000000002', 'Rising thrust', 30, 0),
  ('0a1f0000-0000-4000-8000-000000000003', 'Descending thrust', -30, 0),
];

/// The app database.
@DriftDatabase(
  tables: [
    Sessions,
    TimingDrafts,
    MovementPresets,
    ChartPresets,
    DrillPresets,
    ViewStates,
    StickCalibrations,
    SessionBlobs,
  ],
)
class AppDatabase extends _$AppDatabase {
  /// Opens the database on [executor].
  AppDatabase(super.executor);

  @override
  int get schemaVersion => 1;

  @override
  MigrationStrategy get migration => MigrationStrategy(
    onCreate: (m) => m.createAll(),
    beforeOpen: (details) async {
      await customStatement('PRAGMA foreign_keys = ON');
      await ensureStarterDrills();
    },
  );

  /// Seeds the starter drill presets once.
  Future<void> ensureStarterDrills() async {
    for (final (id, name, elevation, azimuth) in starterDrills) {
      await into(drillPresets).insert(
        DrillPresetsCompanion.insert(
          id: id,
          name: name,
          elevationDeg: elevation,
          azimuthDeg: azimuth,
          isStarter: const Value(true),
        ),
        mode: InsertMode.insertOrIgnore,
      );
    }
  }

  // ------------------------------------------------------------ sessions

  /// The visible sessions matching [q], as the list shows them.
  Stream<List<Session>> watchSessions(SessionQuery q) {
    final query = select(sessions)..where((s) => s.deletedAt.isNull());
    if (q.text.trim().isNotEmpty) {
      final pattern = '%${q.text.trim().replaceAll('%', r'\%')}%';
      query.where(
        (s) =>
            s.name.like(pattern, escapeChar: r'\') |
            s.notes.like(pattern, escapeChar: r'\'),
      );
    }
    if (q.mode != null) query.where((s) => s.mode.equals(q.mode!));
    if (q.from != null) {
      query.where(
        (s) => s.startedAt.isBiggerOrEqualValue(q.from!.millisecondsSinceEpoch),
      );
    }
    if (q.to != null) {
      final end = DateTime(q.to!.year, q.to!.month, q.to!.day + 1);
      query.where(
        (s) => s.startedAt.isSmallerThanValue(end.millisecondsSinceEpoch),
      );
    }
    if (q.minDurationS != null) {
      query.where(
        (s) => s.durationMs.isBiggerOrEqualValue(q.minDurationS! * 1000),
      );
    }
    if (q.hasGaps) query.where((s) => s.gapCount.isBiggerThanValue(0));
    query.orderBy([
      switch (q.sort) {
        SessionSort.newest => (s) => OrderingTerm.desc(s.startedAt),
        SessionSort.oldest => (s) => OrderingTerm.asc(s.startedAt),
        SessionSort.longest => (s) => OrderingTerm.desc(s.durationMs),
        SessionSort.accuracy => (s) => OrderingTerm.desc(s.accuracySummary),
      },
    ]);
    final root = q.lineageRootId;
    if (root == null) return query.watch();
    return query.watch().map((rows) => descendantsOf(root, rows));
  }

  /// The sessions of [rows] that follow [rootId], directly or not.
  static List<Session> descendantsOf(String rootId, List<Session> rows) {
    final byParent = <String, List<Session>>{};
    for (final s in rows) {
      final parent = s.followsId;
      if (parent != null) (byParent[parent] ??= []).add(s);
    }
    final out = <Session>[];
    final queue = [rootId];
    final seen = {rootId};
    while (queue.isNotEmpty) {
      for (final child in byParent[queue.removeLast()] ?? const <Session>[]) {
        if (seen.add(child.id)) {
          out.add(child);
          queue.add(child.id);
        }
      }
    }
    final order = {for (var i = 0; i < rows.length; i++) rows[i].id: i};
    out.sort((a, b) => order[a.id]!.compareTo(order[b.id]!));
    return out;
  }

  /// One visible session.
  Future<Session?> sessionById(String id) => (select(
    sessions,
  )..where((s) => s.id.equals(id) & s.deletedAt.isNull())).getSingleOrNull();

  /// Watches one visible session.
  Stream<Session?> watchSession(String id) => (select(
    sessions,
  )..where((s) => s.id.equals(id) & s.deletedAt.isNull())).watchSingleOrNull();

  /// Inserts or replaces a session row.
  Future<void> upsertSession(SessionsCompanion row) =>
      into(sessions).insertOnConflictUpdate(row);

  /// Changes only the name.
  Future<void> setSessionName(String id, String name) => (update(
    sessions,
  )..where((s) => s.id.equals(id))).write(SessionsCompanion(name: Value(name)));

  /// Changes only the notes.
  Future<void> setSessionNotes(String id, String notes) =>
      (update(sessions)..where((s) => s.id.equals(id))).write(
        SessionsCompanion(notes: Value(notes)),
      );

  /// Hides a session at once; [purgeDeleted] removes it later.
  Future<void> softDeleteSession(String id, int nowMs) =>
      (update(sessions)..where((s) => s.id.equals(id))).write(
        SessionsCompanion(deletedAt: Value(nowMs)),
      );

  /// Brings a soft-deleted session back (the undo).
  Future<void> restoreSession(String id) =>
      (update(sessions)..where((s) => s.id.equals(id))).write(
        const SessionsCompanion(deletedAt: Value(null)),
      );

  /// Removes rows deleted before [cutoffMs]; returns their raw file names so
  /// the caller can delete the files.
  Future<List<String>> purgeDeleted(int cutoffMs) async {
    final doomed = await (select(
      sessions,
    )..where((s) => s.deletedAt.isSmallerThanValue(cutoffMs))).get();
    for (final s in doomed) {
      await (delete(sessions)..where((r) => r.id.equals(s.id))).go();
    }
    return [
      for (final s in doomed)
        if (s.rawFile.isNotEmpty) s.rawFile,
    ];
  }

  /// Number of visible sessions.
  Future<int> sessionCount() async {
    final n = countAll();
    final row =
        await (selectOnly(sessions)
              ..addColumns([n])
              ..where(sessions.deletedAt.isNull()))
            .getSingle();
    return row.read(n) ?? 0;
  }

  /// Removes every user entity; the raw file names are returned.
  Future<List<String>> deleteAllData() async {
    final files = [
      for (final s in await select(sessions).get())
        if (s.rawFile.isNotEmpty) s.rawFile,
    ];
    await transaction(() async {
      await delete(timingDrafts).go();
      await delete(movementPresets).go();
      await delete(chartPresets).go();
      await delete(viewStates).go();
      await delete(stickCalibrations).go();
      await delete(sessionBlobs).go();
      await delete(sessions).go();
      await (delete(
        drillPresets,
      )..where((d) => d.isStarter.equals(false))).go();
    });
    return files;
  }

  // ------------------------------------------------------------- presets

  /// Drill presets: the starters in their fixed order, then the user's by name.
  Stream<List<DrillPreset>> watchDrillPresets() =>
      select(drillPresets).watch().map((rows) {
        final starters = rows.where((d) => d.isStarter).toList()
          ..sort((a, b) => a.id.compareTo(b.id));
        final own = rows.where((d) => !d.isStarter).toList()
          ..sort((a, b) => a.name.compareTo(b.name));
        return [...starters, ...own];
      });

  /// Chart presets by name.
  Stream<List<ChartPreset>> watchChartPresets() => (select(
    chartPresets,
  )..orderBy([(c) => OrderingTerm.asc(c.name)])).watch();

  /// One chart preset.
  Future<ChartPreset?> chartPresetById(String id) =>
      (select(chartPresets)..where((c) => c.id.equals(id))).getSingleOrNull();

  /// Saves a chart preset, replacing one with the same id.
  Future<void> putChartPreset({
    required String id,
    required String name,
    required String json,
    required int nowMs,
  }) => into(chartPresets).insertOnConflictUpdate(
    ChartPresetsCompanion.insert(
      id: id,
      name: name,
      json: json,
      updatedAt: nowMs,
    ),
  );

  /// Removes a chart preset.
  Future<void> deleteChartPreset(String id) =>
      (delete(chartPresets)..where((c) => c.id.equals(id))).go();

  // --------------------------------------------------------- view state

  /// Saved view state of a session or workspace.
  Future<String?> viewState(String entityId) async => (await (select(
    viewStates,
  )..where((v) => v.entityId.equals(entityId))).getSingleOrNull())?.json;

  /// Saves view state.
  Future<void> putViewState(String entityId, String json, int nowMs) =>
      into(viewStates).insertOnConflictUpdate(
        ViewStatesCompanion.insert(
          entityId: entityId,
          json: json,
          updatedAt: nowMs,
        ),
      );

  // ------------------------------------------------------------ blobs

  /// Appends bytes to a stored file (chunked rows).
  Future<void> appendBlob(String fileName, Uint8List bytes) async {
    final top = sessionBlobs.chunkIndex.max();
    final last =
        await (selectOnly(sessionBlobs)
              ..addColumns([top])
              ..where(sessionBlobs.fileName.equals(fileName)))
            .getSingle();
    final next = (last.read(top) ?? -1) + 1;
    await into(sessionBlobs).insert(
      SessionBlobsCompanion.insert(
        fileName: fileName,
        chunkIndex: next,
        bytes: bytes,
      ),
    );
  }

  /// The chunks of a stored file in order.
  Future<List<Uint8List>> blobChunks(String fileName) async => [
    for (final c
        in await (select(sessionBlobs)
              ..where((b) => b.fileName.equals(fileName))
              ..orderBy([(b) => OrderingTerm.asc(b.chunkIndex)]))
            .get())
      c.bytes,
  ];

  /// Removes a stored file.
  Future<void> deleteBlob(String fileName) =>
      (delete(sessionBlobs)..where((b) => b.fileName.equals(fileName))).go();

  /// Replaces a stored file with one chunk.
  Future<void> replaceBlob(String fileName, Uint8List bytes) =>
      transaction(() async {
        await deleteBlob(fileName);
        await into(sessionBlobs).insert(
          SessionBlobsCompanion.insert(
            fileName: fileName,
            chunkIndex: 0,
            bytes: bytes,
          ),
        );
      });

  /// Total bytes in stored files.
  Future<int> blobBytes() async {
    final rows = await select(sessionBlobs).get();
    return rows.fold<int>(0, (sum, r) => sum + r.bytes.length);
  }
}
