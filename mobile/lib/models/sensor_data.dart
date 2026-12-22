class SensorData {
  const SensorData({
    required this.deviceId,
    required this.sensorId,
    required this.bootId,
    required this.sequence,
    required this.recordedAt,
    required this.rawValue,
    required this.processedValue,
    required this.unit,
    required this.sensorStatus,
    required this.firmwareVersion,
    required this.isValid,
    this.isCached = false,
  });

  final String deviceId;
  final String sensorId;
  final String bootId;
  final int sequence;
  final DateTime recordedAt;
  final int rawValue;
  final double? processedValue;
  final String unit;
  final String sensorStatus;
  final String firmwareVersion;
  final bool isValid;
  final bool isCached;

  bool get isFault => sensorStatus.startsWith('fault_');

  factory SensorData.fromJson(Map<String, dynamic> json, {bool isCached = false}) {
    final tsRaw = json['recorded_at'] ?? json['timestamp'];
    return SensorData(
      deviceId: json['device_id'] as String? ?? '',
      sensorId: json['sensor_id'] as String? ?? 'hw827_001',
      bootId: json['boot_id'] as String? ?? '',
      sequence: (json['sequence'] as num?)?.toInt() ?? 0,
      recordedAt: tsRaw is String ? DateTime.parse(tsRaw).toLocal() : DateTime.now(),
      rawValue: (json['raw_value'] as num?)?.toInt() ?? 0,
      processedValue: (json['processed_value'] as num?)?.toDouble(),
      unit: json['unit'] as String? ?? 'bpm',
      sensorStatus: json['sensor_status'] as String? ?? 'unknown',
      firmwareVersion: json['firmware_version'] as String? ?? '',
      isValid: json['is_valid'] as bool? ?? true,
      isCached: isCached,
    );
  }
}

class AggregatedReading {
  const AggregatedReading({
    required this.bucket,
    required this.minValue,
    required this.maxValue,
    required this.avgValue,
    required this.sampleCount,
  });

  final DateTime bucket;
  final double? minValue;
  final double? maxValue;
  final double? avgValue;
  final int sampleCount;

  factory AggregatedReading.fromJson(Map<String, dynamic> json) {
    return AggregatedReading(
      bucket: DateTime.parse(json['bucket'] as String).toLocal(),
      minValue: (json['min_value'] as num?)?.toDouble(),
      maxValue: (json['max_value'] as num?)?.toDouble(),
      avgValue: (json['avg_value'] as num?)?.toDouble(),
      sampleCount: (json['sample_count'] as num?)?.toInt() ?? 0,
    );
  }
}
