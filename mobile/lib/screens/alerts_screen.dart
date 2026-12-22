import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../core/theme/app_theme.dart';
import '../providers/alert_provider.dart';
import '../widgets/alert_card.dart';

class AlertsScreen extends ConsumerWidget {
  const AlertsScreen({super.key, required this.deviceId});
  final String? deviceId;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    if (deviceId == null) {
      return Scaffold(
        appBar: AppBar(title: const Text('Alerts')),
        body: const Center(
          child: Text('Select a device first.', style: TextStyle(color: AppColors.secondaryText)),
        ),
      );
    }

    final alertsAsync = ref.watch(alertsProvider(deviceId!));
    return Scaffold(
      appBar: AppBar(
        title: const Text('Alerts'),
        actions: [
          IconButton(
            icon: const Icon(Icons.refresh),
            onPressed: () => ref.invalidate(alertsProvider(deviceId!)),
          ),
        ],
      ),
      body: alertsAsync.when(
        loading: () => const Center(child: CircularProgressIndicator()),
        error: (_, __) => const Center(
          child: Text('Could not load alerts.', style: TextStyle(color: AppColors.error)),
        ),
        data: (alerts) {
          if (alerts.isEmpty) {
            return const Center(
              child: Text('No alerts recorded.', style: TextStyle(color: AppColors.secondaryText)),
            );
          }
          return ListView.separated(
            padding: const EdgeInsets.all(16),
            itemCount: alerts.length,
            separatorBuilder: (_, __) => const SizedBox(height: 8),
            itemBuilder: (_, i) => AlertCard(alert: alerts[i]),
          );
        },
      ),
    );
  }
}
