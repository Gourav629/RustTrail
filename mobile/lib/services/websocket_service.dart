import 'dart:async';
import 'dart:convert';
import 'dart:math';

import 'package:web_socket_channel/web_socket_channel.dart';

import '../core/config/app_config.dart';

enum WsConnectionState { disconnected, connecting, connected }

class WebSocketService {
  WebSocketChannel? _channel;
  StreamSubscription? _sub;
  Timer? _retryTimer;
  bool _disposed = false;
  int _attempt = 0;

  final _eventController = StreamController<Map<String, dynamic>>.broadcast();
  final _stateController = StreamController<WsConnectionState>.broadcast();

  Stream<Map<String, dynamic>> get events => _eventController.stream;
  Stream<WsConnectionState> get states => _stateController.stream;

  void connect({
    required String apiBaseUrl,
    required String deviceId,
    required Future<String?> Function() tokenProvider,
  }) {
    _disposed = false;
    _retryTimer?.cancel();
    _open(apiBaseUrl, deviceId, tokenProvider);
  }

  Future<void> _open(
    String apiBaseUrl,
    String deviceId,
    Future<String?> Function() tokenProvider,
  ) async {
    if (_disposed) return;
    _stateController.add(WsConnectionState.connecting);

    final token = await tokenProvider();
    if (_disposed || token == null || token.isEmpty) {
      _stateController.add(WsConnectionState.disconnected);
      return;
    }

    final uri = Uri.parse(AppConfig.toWsUrl(apiBaseUrl, deviceId, token));
    try {
      _channel = WebSocketChannel.connect(uri);
      await _channel!.ready;
      if (_disposed) {
        await _channel?.sink.close();
        return;
      }
      _attempt = 0;
      _stateController.add(WsConnectionState.connected);

      _sub = _channel!.stream.listen(
        (raw) {
          if (raw is String) {
            try {
              final decoded = jsonDecode(raw);
              if (decoded is Map<String, dynamic>) {
                _eventController.add(decoded);
              }
            } catch (_) {}
          }
        },
        onError: (_) => _scheduleReconnect(apiBaseUrl, deviceId, tokenProvider),
        onDone: () => _scheduleReconnect(apiBaseUrl, deviceId, tokenProvider),
        cancelOnError: true,
      );
    } catch (_) {
      _scheduleReconnect(apiBaseUrl, deviceId, tokenProvider);
    }
  }

  void _scheduleReconnect(
    String apiBaseUrl,
    String deviceId,
    Future<String?> Function() tokenProvider,
  ) {
    if (_disposed) return;
    _stateController.add(WsConnectionState.disconnected);
    _sub?.cancel();
    final delaySecs = min(30, pow(2, min(_attempt, 5)).toInt());
    _attempt += 1;
    _retryTimer?.cancel();
    _retryTimer = Timer(
      Duration(seconds: delaySecs),
      () => _open(apiBaseUrl, deviceId, tokenProvider),
    );
  }

  Future<void> disconnect() async {
    _disposed = true;
    _retryTimer?.cancel();
    await _sub?.cancel();
    await _channel?.sink.close();
    _channel = null;
    _stateController.add(WsConnectionState.disconnected);
  }

  void dispose() {
    disconnect();
    _eventController.close();
    _stateController.close();
  }
}
