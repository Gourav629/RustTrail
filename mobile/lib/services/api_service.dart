import '../core/constants/api_constants.dart';
import '../core/networking/api_client.dart';
import '../models/alert.dart';
import '../models/sensor_data.dart';

class ApiService {
  ApiService(this._client);
  final ApiClient _client;

  Future<SensorData?> latestTelemetry(String deviceId) async {
    final resp = await _client.dio.get(ApiConstants.latestTelemetry(deviceId));
    if (resp.data == null) return null;
    return SensorData.fromJson(resp.data as Map<String, dynamic>);
  }

  Future<List<SensorData>> rawTelemetry(
    String deviceId, {
    DateTime? start,
    DateTime? end,
    int limit = 100,
    int offset = 0,
  }) async {
    final resp = await _client.dio.get(
      ApiConstants.telemetry(deviceId),
      queryParameters: {
        'bucket': 'raw',
        'limit': limit,
        'offset': offset,
        if (start != null) 'start': start.toUtc().toIso8601String(),
        if (end != null) 'end': end.toUtc().toIso8601String(),
      },
    );
    final items = (resp.data as Map<String, dynamic>)['items'] as List<dynamic>;
    return items.map((e) => SensorData.fromJson(e as Map<String, dynamic>)).toList();
  }

  Future<List<AggregatedReading>> aggregatedTelemetry(
    String deviceId, {
    required String bucket, // 'hour' or 'day'
    DateTime? start,
    DateTime? end,
    int limit = 120,
  }) async {
    final resp = await _client.dio.get(
      ApiConstants.telemetry(deviceId),
      queryParameters: {
        'bucket': bucket,
        'limit': limit,
        if (start != null) 'start': start.toUtc().toIso8601String(),
        if (end != null) 'end': end.toUtc().toIso8601String(),
      },
    );
    final items = (resp.data as Map<String, dynamic>)['items'] as List<dynamic>;
    return items
        .map((e) => AggregatedReading.fromJson(e as Map<String, dynamic>))
        .toList();
  }

  Future<List<DeviceAlert>> alerts(String deviceId, {int limit = 50}) async {
    final resp = await _client.dio.get(
      ApiConstants.alerts(deviceId),
      queryParameters: {'limit': limit},
    );
    final list = resp.data as List<dynamic>;
    return list.map((e) => DeviceAlert.fromJson(e as Map<String, dynamic>)).toList();
  }

  Future<void> sendCommand(
    String deviceId, {
    required String command,
    int? intervalMs,
  }) async {
    await _client.dio.post(
      ApiConstants.commands(deviceId),
      data: {
        'command': command,
        if (intervalMs != null) 'interval_ms': intervalMs,
      },
    );
  }
}
