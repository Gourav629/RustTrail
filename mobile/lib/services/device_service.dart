import '../core/constants/api_constants.dart';
import '../core/networking/api_client.dart';
import '../models/device.dart';
import '../models/device_status.dart';

class DeviceService {
  DeviceService(this._client);
  final ApiClient _client;

  Future<List<Device>> listDevices() async {
    final resp = await _client.dio.get(ApiConstants.devices);
    final list = resp.data as List<dynamic>;
    return list.map((e) => Device.fromJson(e as Map<String, dynamic>)).toList();
  }

  Future<Device> registerDevice(String deviceId, String name) async {
    await _client.dio.post(
      ApiConstants.devices,
      data: {'device_id': deviceId.trim(), 'name': name.trim()},
    );
    final resp = await _client.dio.get(ApiConstants.device(deviceId.trim()));
    return Device.fromJson(resp.data as Map<String, dynamic>);
  }

  Future<DeviceStatus> getStatus(String deviceId) async {
    final resp = await _client.dio.get(ApiConstants.deviceStatus(deviceId));
    return DeviceStatus.fromJson(resp.data as Map<String, dynamic>);
  }
}
