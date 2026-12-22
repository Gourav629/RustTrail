import 'package:dio/dio.dart';

import '../core/constants/api_constants.dart';
import '../core/networking/api_client.dart';

class AuthService {
  AuthService(this._client);
  final ApiClient _client;

  Future<String> login(String email, String password) =>
      _authenticate(ApiConstants.login, email, password);

  Future<String> register(String email, String password) =>
      _authenticate(ApiConstants.register, email, password);

  Future<String> _authenticate(String path, String email, String password) async {
    final resp = await _client.dio.post(
      path,
      data: {'email': email.trim(), 'password': password},
    );
    final data = resp.data as Map<String, dynamic>;
    await _client.storage.write(
      key: ApiClient.keyAccessToken,
      value: data['access_token'] as String,
    );
    await _client.storage.write(
      key: ApiClient.keyRefreshToken,
      value: data['refresh_token'] as String,
    );
    final userEmail = data['email'] as String? ?? email.trim();
    await _client.storage.write(key: ApiClient.keyEmail, value: userEmail);
    return userEmail;
  }

  Future<void> logout() async {
    final refreshToken = await _client.storage.read(key: ApiClient.keyRefreshToken);
    if (refreshToken != null && refreshToken.isNotEmpty) {
      try {
        await _client.dio.post(
          ApiConstants.logout,
          data: {'refresh_token': refreshToken},
          options: Options(receiveTimeout: const Duration(seconds: 5)),
        );
      } catch (_) {}
    }
    await _client.storage.delete(key: ApiClient.keyAccessToken);
    await _client.storage.delete(key: ApiClient.keyRefreshToken);
    await _client.storage.delete(key: ApiClient.keyEmail);
  }

  Future<String?> savedEmail() async {
    final token = await _client.storage.read(key: ApiClient.keyAccessToken);
    if (token == null || token.isEmpty) return null;
    return _client.storage.read(key: ApiClient.keyEmail);
  }

  Future<String?> accessToken() => _client.storage.read(key: ApiClient.keyAccessToken);
}
