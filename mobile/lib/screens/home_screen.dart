import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../providers/device_provider.dart';
import 'alerts_screen.dart';
import 'dashboard_screen.dart';
import 'device_list_screen.dart';
import 'history_screen.dart';
import 'settings_screen.dart';

class HomeScreen extends ConsumerStatefulWidget {
  const HomeScreen({super.key});

  @override
  ConsumerState<HomeScreen> createState() => _HomeScreenState();
}

class _HomeScreenState extends ConsumerState<HomeScreen> {
  int _index = 0;

  @override
  Widget build(BuildContext context) {
    final devicesAsync = ref.watch(devicesProvider);
    final selectedId = ref.watch(selectedDeviceIdProvider);

    final activeDeviceId = devicesAsync.maybeWhen(
      data: (list) {
        if (list.isEmpty) return null;
        if (selectedId != null && list.any((d) => d.deviceId == selectedId)) {
          return selectedId;
        }
        return list.first.deviceId;
      },
      orElse: () => selectedId,
    );

    final screens = <Widget>[
      activeDeviceId != null
          ? DashboardScreen(deviceId: activeDeviceId)
          : const DeviceListScreen(),
      const DeviceListScreen(),
      HistoryScreen(deviceId: activeDeviceId),
      AlertsScreen(deviceId: activeDeviceId),
      const SettingsScreen(),
    ];

    return Scaffold(
      body: screens[_index],
      bottomNavigationBar: NavigationBar(
        selectedIndex: _index,
        onDestinationSelected: (i) => setState(() => _index = i),
        destinations: const [
          NavigationDestination(icon: Icon(Icons.monitor_heart), label: 'Live'),
          NavigationDestination(icon: Icon(Icons.memory), label: 'Devices'),
          NavigationDestination(icon: Icon(Icons.show_chart), label: 'History'),
          NavigationDestination(icon: Icon(Icons.notifications_none), label: 'Alerts'),
          NavigationDestination(icon: Icon(Icons.settings_outlined), label: 'Settings'),
        ],
      ),
    );
  }
}
