import 'package:flutter_test/flutter_test.dart';
import 'package:hw827_monitor/core/config/app_config.dart';
import 'package:hw827_monitor/models/sensor_data.dart';

void main() {
  test('AppConfig converts http/https to ws/wss with encoded token', () {
    expect(
      AppConfig.toWsUrl('https://iot.example.com/', 'esp32_001', 'abc+123'),
      'wss://iot.example.com/ws/devices/esp32_001?token=abc%2B123',
    );
    expect(
      AppConfig.toWsUrl('http://10.0.2.2:8080', 'esp32_001', 'tok'),
      'ws://10.0.2.2:8080/ws/devices/esp32_001?token=tok',
    );
  });

  test('SensorData parses telemetry JSON and marks faults', () {
    final d = SensorData.fromJson({
      'device_id': 'esp32_001',
      'sensor_id': 'hw827_001',
      'boot_id': 'boot-1',
      'sequence': 42,
      'recorded_at': '2026-12-22T05:20:00Z',
      'raw_value': 1800,
      'processed_value': 72.5,
      'unit': 'bpm',
      'sensor_status': 'fault_flatline',
      'firmware_version': '0.3.0',
      'is_valid': false,
    });
    expect(d.sequence, 42);
    expect(d.processedValue, 72.5);
    expect(d.isFault, isTrue);
    expect(d.isCached, isFalse);
  });
}
