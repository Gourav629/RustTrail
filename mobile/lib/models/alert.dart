class DeviceAlert {
  const DeviceAlert({
    required this.id,
    required this.deviceId,
    required this.alertType,
    required this.detail,
    required this.severity,
    required this.createdAt,
  });

  final String id;
  final String deviceId;
  final String alertType;
  final String detail;
  final String severity;
  final DateTime createdAt;

  factory DeviceAlert.fromJson(Map<String, dynamic> json) {
    final ts = json['created_at'] ?? json['timestamp'];
    return DeviceAlert(
      id: json['id'] as String? ?? '',
      deviceId: json['device_id'] as String? ?? '',
      alertType: json['alert_type'] as String? ?? 'unknown',
      detail: json['detail'] as String? ?? '',
      severity: json['severity'] as String? ?? 'warning',
      createdAt: ts is String ? DateTime.parse(ts).toLocal() : DateTime.now(),
    );
  }
}
