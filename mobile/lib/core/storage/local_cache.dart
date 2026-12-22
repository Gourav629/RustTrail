import 'package:path/path.dart' as p;
import 'package:path_provider/path_provider.dart';
import 'package:sqflite/sqflite.dart';

import '../../models/sensor_data.dart';

/// Local SQLite cache for recent readings (always marked as cached when shown offline).
class LocalCache {
  Database? _db;

  Future<Database> _open() async {
    if (_db != null) return _db!;
    final dir = await getApplicationDocumentsDirectory();
    _db = await openDatabase(
      p.join(dir.path, 'hw827_cache.db'),
      version: 1,
      onCreate: (db, _) async {
        await db.execute('''
          CREATE TABLE readings (
            device_id TEXT NOT NULL,
            boot_id TEXT NOT NULL,
            sequence INTEGER NOT NULL,
            recorded_at TEXT NOT NULL,
            raw_value INTEGER NOT NULL,
            processed_value REAL,
            unit TEXT NOT NULL,
            sensor_status TEXT NOT NULL,
            firmware_version TEXT NOT NULL,
            is_valid INTEGER NOT NULL,
            PRIMARY KEY (device_id, boot_id, sequence)
          )
        ''');
      },
    );
    return _db!;
  }

  Future<void> saveReading(SensorData d) async {
    final db = await _open();
    await db.insert(
      'readings',
      {
        'device_id': d.deviceId,
        'boot_id': d.bootId,
        'sequence': d.sequence,
        'recorded_at': d.recordedAt.toUtc().toIso8601String(),
        'raw_value': d.rawValue,
        'processed_value': d.processedValue,
        'unit': d.unit,
        'sensor_status': d.sensorStatus,
        'firmware_version': d.firmwareVersion,
        'is_valid': d.isValid ? 1 : 0,
      },
      conflictAlgorithm: ConflictAlgorithm.ignore,
    );
  }

  Future<List<SensorData>> recentReadings(String deviceId, {int limit = 60}) async {
    final db = await _open();
    final rows = await db.query(
      'readings',
      where: 'device_id = ?',
      whereArgs: [deviceId],
      orderBy: 'recorded_at DESC',
      limit: limit,
    );
    return rows
        .map((r) => SensorData(
              deviceId: r['device_id'] as String,
              sensorId: 'hw827_001',
              bootId: r['boot_id'] as String,
              sequence: r['sequence'] as int,
              recordedAt: DateTime.parse(r['recorded_at'] as String),
              rawValue: r['raw_value'] as int,
              processedValue: (r['processed_value'] as num?)?.toDouble(),
              unit: r['unit'] as String,
              sensorStatus: r['sensor_status'] as String,
              firmwareVersion: r['firmware_version'] as String,
              isValid: (r['is_valid'] as int) == 1,
              isCached: true,
            ))
        .toList();
  }
}
