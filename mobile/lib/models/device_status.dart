class DeviceStatus {
  const DeviceStatus({
    required this.deviceId,
    required this.online,
    required this.state,
    required this.sensorStatus,
    this.bootId,
    this.rssiDbm,
    this.freeHeapBytes,
    this.lastSequence,
    this.lastSeenAt,
  });

  final String deviceId;
  final bool online;
  final String state;
  final String sensorStatus;
  final String? bootId;
  final int? rssiDbm;
  final int? freeHeapBytes;
  final int? lastSequence;
  final DateTime? lastSeenAt;

  factory DeviceStatus.fromJson(Map<String, dynamic> json) {
    return DeviceStatus(
      deviceId: json['device_id'] as String? ?? '',
      online: json['online'] as bool? ?? (json['state'] == 'online'),
      state: json['state'] as String? ?? 'offline',
      sensorStatus: json['sensor_status'] as String? ?? 'unknown',
      bootId: json['boot_id'] as String?,
      rssiDbm: (json['rssi_dbm'] as num?)?.toInt(),
      freeHeapBytes: (json['free_heap_bytes'] as num?)?.toInt(),
      lastSequence: (json['last_sequence'] as num?)?.toInt(),
      lastSeenAt: json['last_seen_at'] is String
          ? DateTime.parse(json['last_seen_at'] as String).toLocal()
          : null,
    );
  }
}
