import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../models/alert.dart';
import 'auth_provider.dart';

final alertsProvider = FutureProvider.autoDispose.family<List<DeviceAlert>, String>(
  (ref, deviceId) => ref.watch(apiServiceProvider).alerts(deviceId),
);
