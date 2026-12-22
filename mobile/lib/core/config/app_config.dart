/// Runtime-configurable backend endpoint.
/// Production builds should pass `--dart-define=API_BASE_URL=https://YOUR_DOMAIN`.
class AppConfig {
  static const String defaultApiBaseUrl = String.fromEnvironment(
    'API_BASE_URL',
    defaultValue: 'http://10.0.2.2:8080',
  );

  static String toWsUrl(String apiBaseUrl, String deviceId, String accessToken) {
    final trimmed = apiBaseUrl.endsWith('/')
        ? apiBaseUrl.substring(0, apiBaseUrl.length - 1)
        : apiBaseUrl;
    final wsBase = trimmed.startsWith('https://')
        ? trimmed.replaceFirst('https://', 'wss://')
        : trimmed.replaceFirst('http://', 'ws://');
    return '$wsBase/ws/devices/$deviceId?token=${Uri.encodeQueryComponent(accessToken)}';
  }
}
