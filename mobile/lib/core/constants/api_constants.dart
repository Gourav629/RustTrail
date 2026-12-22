class ApiConstants {
  static const String register = '/api/v1/auth/register';
  static const String login = '/api/v1/auth/login';
  static const String refresh = '/api/v1/auth/refresh';
  static const String logout = '/api/v1/auth/logout';
  static const String devices = '/api/v1/devices';

  static String device(String id) => '/api/v1/devices/$id';
  static String deviceStatus(String id) => '/api/v1/devices/$id/status';
  static String telemetry(String id) => '/api/v1/devices/$id/telemetry';
  static String latestTelemetry(String id) => '/api/v1/devices/$id/telemetry/latest';
  static String alerts(String id) => '/api/v1/devices/$id/alerts';
  static String commands(String id) => '/api/v1/devices/$id/commands';
}
