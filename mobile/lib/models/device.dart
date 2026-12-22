class Device {
  const Device({
    required this.deviceId,
    required this.name,
    required this.sensorId,
    this.firmwareVersion,
    this.online = false,
    this.state = 'offline',
    this.sensorStatus = 'unknown',
    this.rssiDbm,
    this.lastSeenAt,
  });

  final String deviceId;
  final String name;
  final String sensorId;
  final String? firmwareVersion;
  final bool online;
  final String state;
  final String sensorStatus;
  final int? rssiDbm;
  final DateTime? lastSeenAt;

  factory Device.fromJson(Map<String, dynamic> json) {
    return Device(
      deviceId: json['device_id'] as String,
      name: json['name'] as String? ?? json['device_id'] as String,
      sensorId: json['sensor_id'] as String? ?? 'hw827_001',
      firmwareVersion: json['firmware_version'] as String?,
      online: json['online'] as bool? ?? false,
      state: json['state'] as String? ?? 'offline',
      sensorStatus: json['sensor_status'] as String? ?? 'unknown',
      rssiDbm: (json['rssi_dbm'] as num?)?.toInt(),
      lastSeenAt: json['last_seen_at'] is String
          ? DateTime.parse(json['last_seen_at'] as String).toLocal()
          : null,
    );
  }
}
