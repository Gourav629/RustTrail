import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../core/storage/local_cache.dart';
import '../models/alert.dart';
import '../models/device_status.dart';
import '../models/sensor_data.dart';
import '../services/api_service.dart';
import '../services/auth_service.dart';
import '../services/device_service.dart';
import '../services/websocket_service.dart';
import 'auth_provider.dart';

class LiveTelemetryState {
  const LiveTelemetryState({
    this.wsState = WsConnectionState.disconnected,
    this.latest,
    this.status,
    this.history = const [],
    this.liveAlerts = const [],
    this.error,
  });

  final WsConnectionState wsState;
  final SensorData? latest;
  final DeviceStatus? status;
  final List<SensorData> history;
  final List<DeviceAlert> liveAlerts;
  final String? error;

  bool get isCloudConnected => wsState == WsConnectionState.connected;

  LiveTelemetryState copyWith({
    WsConnectionState? wsState,
    SensorData? latest,
    DeviceStatus? status,
    List<SensorData>? history,
    List<DeviceAlert>? liveAlerts,
    String? error,
  }) {
    return LiveTelemetryState(
      wsState: wsState ?? this.wsState,
      latest: latest ?? this.latest,
      status: status ?? this.status,
      history: history ?? this.history,
      liveAlerts: liveAlerts ?? this.liveAlerts,
      error: error,
    );
  }
}

class LiveTelemetryNotifier extends StateNotifier<LiveTelemetryState> {
  LiveTelemetryNotifier({
    required this.deviceId,
    required this.apiBaseUrl,
    required this.api,
    required this.deviceService,
    required this.authService,
    required this.cache,
  }) : super(const LiveTelemetryState()) {
    _start();
  }

  final String deviceId;
  final String apiBaseUrl;
  final ApiService api;
  final DeviceService deviceService;
  final AuthService authService;
  final LocalCache cache;
  final WebSocketService _ws = WebSocketService();

  StreamSubscription? _eventSub;
  StreamSubscription? _stateSub;

  Future<void> _start() async {
    // Load initial snapshot from backend; fall back to clearly-marked SQLite cache.
    try {
      final status = await deviceService.getStatus(deviceId);
      final recent = await api.rawTelemetry(deviceId, limit: 60);
      final ordered = recent.reversed.toList();
      if (mounted) {
        state = state.copyWith(
          status: status,
          latest: ordered.isNotEmpty ? ordered.last : null,
          history: ordered,
        );
      }
      for (final item in ordered) {
        await cache.saveReading(item);
      }
    } catch (_) {
      final cached = await cache.recentReadings(deviceId, limit: 60);
      if (mounted && cached.isNotEmpty) {
        final ordered = cached.reversed.toList();
        state = state.copyWith(
          latest: ordered.last,
          history: ordered,
          error: 'Showing cached readings — cloud unavailable.',
        );
      }
    }

    _stateSub = _ws.states.listen((wsState) {
      if (mounted) state = state.copyWith(wsState: wsState);
    });
    _eventSub = _ws.events.listen(_handleEvent);
    _ws.connect(
      apiBaseUrl: apiBaseUrl,
      deviceId: deviceId,
      tokenProvider: authService.accessToken,
    );
  }

  void _handleEvent(Map<String, dynamic> event) {
    final type = event['type'] as String?;
    final data = event['data'];
    if (data is! Map<String, dynamic>) return;

    if (type == 'telemetry') {
      final reading = SensorData.fromJson(data);
      final next = [...state.history, reading];
      final trimmed = next.length > 60 ? next.sublist(next.length - 60) : next;
      state = state.copyWith(latest: reading, history: trimmed, error: null);
      cache.saveReading(reading);
    } else if (type == 'status') {
      state = state.copyWith(status: DeviceStatus.fromJson(data));
    } else if (type == 'alert') {
      final alert = DeviceAlert.fromJson(data);
      state = state.copyWith(liveAlerts: [alert, ...state.liveAlerts].take(20).toList());
    }
  }

  @override
  void dispose() {
    _eventSub?.cancel();
    _stateSub?.cancel();
    _ws.dispose();
    super.dispose();
  }
}

final liveTelemetryProvider = StateNotifierProvider.autoDispose
    .family<LiveTelemetryNotifier, LiveTelemetryState, String>((ref, deviceId) {
  return LiveTelemetryNotifier(
    deviceId: deviceId,
    apiBaseUrl: ref.watch(apiBaseUrlProvider),
    api: ref.watch(apiServiceProvider),
    deviceService: ref.watch(deviceServiceProvider),
    authService: ref.watch(authServiceProvider),
    cache: ref.watch(localCacheProvider),
  );
});
