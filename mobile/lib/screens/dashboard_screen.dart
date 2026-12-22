import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../core/theme/app_theme.dart';
import '../providers/auth_provider.dart';
import '../providers/telemetry_provider.dart';
import '../services/websocket_service.dart';
import '../widgets/connection_indicator.dart';
import '../widgets/live_chart.dart';
import '../widgets/sensor_card.dart';

class DashboardScreen extends ConsumerStatefulWidget {
  const DashboardScreen({super.key, required this.deviceId});
  final String deviceId;

  @override
  ConsumerState<DashboardScreen> createState() => _DashboardScreenState();
}

class _DashboardScreenState extends ConsumerState<DashboardScreen> {
  bool _showRaw = false;

  Future<void> _sendCommand(String command, {int? intervalMs}) async {
    try {
      await ref.read(apiServiceProvider).sendCommand(
            widget.deviceId,
            command: command,
            intervalMs: intervalMs,
          );
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(content: Text('Command sent: $command')),
        );
      }
    } catch (_) {
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          const SnackBar(
            backgroundColor: AppColors.error,
            content: Text('Failed to send command.'),
          ),
        );
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    final live = ref.watch(liveTelemetryProvider(widget.deviceId));
    final deviceOnline = live.status?.online ?? false;

    final cloudLabel = live.wsState == WsConnectionState.connected
        ? 'Cloud Live'
        : live.wsState == WsConnectionState.connecting
            ? 'Connecting...'
            : 'Cloud Lost';
    final cloudColor = live.wsState == WsConnectionState.connected
        ? AppColors.primary
        : live.wsState == WsConnectionState.connecting
            ? AppColors.warning
            : AppColors.error;

    return Scaffold(
      appBar: AppBar(
        title: Text(widget.deviceId),
        actions: [
          Padding(
            padding: const EdgeInsets.only(right: 12),
            child: ConnectionIndicator(
              label: cloudLabel,
              color: cloudColor,
              pulse: live.isCloudConnected,
            ),
          ),
        ],
      ),
      body: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          if (live.error != null) ...[
            Card(
              color: AppColors.warning.withValues(alpha: 0.12),
              child: Padding(
                padding: const EdgeInsets.all(12),
                child: Text(live.error!, style: const TextStyle(color: AppColors.warning)),
              ),
            ),
            const SizedBox(height: 12),
          ],
          Row(
            children: [
              ConnectionIndicator(
                label: deviceOnline ? 'Device Online' : 'Device Offline',
                color: deviceOnline ? AppColors.primary : AppColors.error,
                pulse: deviceOnline,
              ),
              const SizedBox(width: 8),
              if (live.status?.rssiDbm != null)
                Text(
                  'Wi-Fi ${live.status!.rssiDbm} dBm',
                  style: const TextStyle(color: AppColors.secondaryText, fontSize: 12),
                ),
            ],
          ),
          const SizedBox(height: 12),
          SensorCard(
            reading: live.latest,
            isCloudConnected: live.isCloudConnected,
          ),
          const SizedBox(height: 12),
          Row(
            mainAxisAlignment: MainAxisAlignment.end,
            children: [
              ChoiceChip(
                label: const Text('BPM'),
                selected: !_showRaw,
                onSelected: (_) => setState(() => _showRaw = false),
              ),
              const SizedBox(width: 8),
              ChoiceChip(
                label: const Text('Raw ADC'),
                selected: _showRaw,
                onSelected: (_) => setState(() => _showRaw = true),
              ),
            ],
          ),
          const SizedBox(height: 8),
          LiveChart(readings: live.history, showRaw: _showRaw),
          const SizedBox(height: 16),
          const Text(
            'REMOTE COMMANDS',
            style: TextStyle(
              color: AppColors.secondaryText,
              fontSize: 12,
              letterSpacing: 1.0,
              fontWeight: FontWeight.w600,
            ),
          ),
          const SizedBox(height: 8),
          Wrap(
            spacing: 8,
            runSpacing: 8,
            children: [
              OutlinedButton.icon(
                onPressed: () => _sendCommand('request_reading'),
                icon: const Icon(Icons.refresh, size: 18),
                label: const Text('Read Now'),
              ),
              OutlinedButton.icon(
                onPressed: () => _sendCommand('request_diagnostics'),
                icon: const Icon(Icons.health_and_safety_outlined, size: 18),
                label: const Text('Diagnostics'),
              ),
              OutlinedButton.icon(
                onPressed: () => _sendCommand('set_interval', intervalMs: 2000),
                icon: const Icon(Icons.timer_outlined, size: 18),
                label: const Text('2s Interval'),
              ),
              OutlinedButton.icon(
                onPressed: () => _sendCommand('set_interval', intervalMs: 1000),
                icon: const Icon(Icons.speed, size: 18),
                label: const Text('1s Interval'),
              ),
              OutlinedButton.icon(
                style: OutlinedButton.styleFrom(foregroundColor: AppColors.error),
                onPressed: () => _sendCommand('restart'),
                icon: const Icon(Icons.restart_alt, size: 18),
                label: const Text('Restart ESP32'),
              ),
            ],
          ),
          const SizedBox(height: 16),
          const Text(
            'Note: HW-827 is an educational/prototyping optical PPG sensor, not a medical device.',
            style: TextStyle(color: AppColors.secondaryText, fontSize: 11),
          ),
        ],
      ),
    );
  }
}
