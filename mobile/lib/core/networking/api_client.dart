import 'package:dio/dio.dart';
import 'package:flutter_secure_storage/flutter_secure_storage.dart';

import '../constants/api_constants.dart';

class ApiClient {
  ApiClient({
    required String baseUrl,
    required this.storage,
    required this.onSessionExpired,
  }) : dio = Dio(BaseOptions(
          baseUrl: baseUrl,
          connectTimeout: const Duration(seconds: 10),
          receiveTimeout: const Duration(seconds: 15),
          headers: {'Content-Type': 'application/json'},
        )) {
    dio.interceptors.add(InterceptorsWrapper(
      onRequest: (options, handler) async {
        final token = await storage.read(key: keyAccessToken);
        if (token != null && token.isNotEmpty) {
          options.headers['Authorization'] = 'Bearer $token';
        }
        handler.next(options);
      },
      onError: (err, handler) async {
        final isAuthRoute = err.requestOptions.path.startsWith('/api/v1/auth/');
        final retried = err.requestOptions.extra['retried'] == true;
        if (err.response?.statusCode == 401 && !isAuthRoute && !retried) {
          final refreshed = await _tryRefresh();
          if (refreshed) {
            final req = err.requestOptions;
            req.extra['retried'] = true;
            final newToken = await storage.read(key: keyAccessToken);
            req.headers['Authorization'] = 'Bearer $newToken';
            try {
              final response = await dio.fetch(req);
              return handler.resolve(response);
            } catch (_) {}
          }
          await onSessionExpired();
        }
        handler.next(err);
      },
    ));
  }

  static const keyAccessToken = 'access_token';
  static const keyRefreshToken = 'refresh_token';
  static const keyEmail = 'user_email';
  static const keyApiBaseUrl = 'api_base_url';

  final Dio dio;
  final FlutterSecureStorage storage;
  final Future<void> Function() onSessionExpired;
  bool _refreshing = false;

  void updateBaseUrl(String baseUrl) {
    dio.options.baseUrl = baseUrl;
  }

  Future<bool> _tryRefresh() async {
    if (_refreshing) return false;
    _refreshing = true;
    try {
      final refreshToken = await storage.read(key: keyRefreshToken);
      if (refreshToken == null || refreshToken.isEmpty) return false;
      final fresh = Dio(BaseOptions(baseUrl: dio.options.baseUrl));
      final resp = await fresh.post(
        ApiConstants.refresh,
        data: {'refresh_token': refreshToken},
      );
      final data = resp.data as Map<String, dynamic>;
      await storage.write(key: keyAccessToken, value: data['access_token'] as String);
      await storage.write(key: keyRefreshToken, value: data['refresh_token'] as String);
      return true;
    } catch (_) {
      return false;
    } finally {
      _refreshing = false;
    }
  }
}
