import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../models/device.dart';
import 'auth_provider.dart';

final devicesProvider = FutureProvider<List<Device>>((ref) async {
  final auth = ref.watch(authProvider);
  if (!auth.isAuthenticated) return const [];
  return ref.watch(deviceServiceProvider).listDevices();
});

final selectedDeviceIdProvider = StateProvider<String?>((ref) => null);
