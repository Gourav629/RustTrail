import 'package:flutter/material.dart';
import 'package:intl/intl.dart';

import '../core/theme/app_theme.dart';
import '../models/sensor_data.dart';
import 'connection_indicator.dart';

class SensorCard extends StatelessWidget {
  const SensorCard({
    super.key,
    required this.reading,
    required this.isCloudConnected,
  });

  final SensorData? reading;
  final bool isCloudConnected;

  @override
  Widget build(BuildContext context) {
    final r = reading;
    final hasLiveBpm = r?.processedValue != null;
    final isStale = r != null && (r.isCached || !isCloudConnected);
    final status = r?.sensorStatus ?? 'unknown';

    return Card(
      child: Padding(
        padding: const EdgeInsets.all(20),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Row(
              mainAxisAlignment: MainAxisAlignment.spaceBetween,
              children: [
                const Text(
                  'HW-827 PPG READING',
                  style: TextStyle(
                    color: AppColors.secondaryText,
                    fontSize: 12,
                    letterSpacing: 1.1,
                    fontWeight: FontWeight.w600,
                  ),
                ),
                ConnectionIndicator(
                  label: sensorStatusLabel(status),
                  color: sensorStatusColor(status),
                  pulse: status == 'active' && !isStale,
                ),
              ],
            ),
            const SizedBox(height: 16),
            Row(
              crossAxisAlignment: CrossAxisAlignment.baseline,
              textBaseline: TextBaseline.alphabetic,
              children: [
                Text(
                  hasLiveBpm ? r!.processedValue!.toStringAsFixed(1) : '--',
                  style: TextStyle(
                    fontSize: 52,
                    fontWeight: FontWeight.w700,
                    color: isStale
                        ? AppColors.secondaryText
                        : (r?.isFault == true ? AppColors.error : AppColors.text),
                  ),
                ),
                const SizedBox(width: 8),
                Text(
                  r?.unit.toUpperCase() ?? 'BPM',
                  style: const TextStyle(
                    fontSize: 18,
                    color: AppColors.primary,
                    fontWeight: FontWeight.w600,
                  ),
                ),
              ],
            ),
            if (isStale) ...[
              const SizedBox(height: 8),
              Container(
                padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 4),
                decoration: BoxDecoration(
                  color: AppColors.warning.withValues(alpha: 0.14),
                  borderRadius: BorderRadius.circular(8),
                ),
                child: Text(
                  r.isCached
                      ? 'CACHED READING — not live'
                      : 'LAST KNOWN — cloud disconnected',
                  style: const TextStyle(
                    color: AppColors.warning,
                    fontSize: 12,
                    fontWeight: FontWeight.w600,
                  ),
                ),
              ),
            ],
            const SizedBox(height: 16),
            Row(
              mainAxisAlignment: MainAxisAlignment.spaceBetween,
              children: [
                _Meta(label: 'RAW ADC', value: r != null ? '${r.rawValue}' : '--'),
                _Meta(label: 'SEQ', value: r != null ? '#${r.sequence}' : '--'),
                _Meta(
                  label: 'UPDATED',
                  value: r != null ? DateFormat('HH:mm:ss').format(r.recordedAt) : '--',
                ),
              ],
            ),
          ],
        ),
      ),
    );
  }
}

class _Meta extends StatelessWidget {
  const _Meta({required this.label, required this.value});
  final String label;
  final String value;

  @override
  Widget build(BuildContext context) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(
          label,
          style: const TextStyle(color: AppColors.secondaryText, fontSize: 11),
        ),
        const SizedBox(height: 2),
        Text(
          value,
          style: const TextStyle(
            color: AppColors.text,
            fontSize: 14,
            fontWeight: FontWeight.w600,
          ),
        ),
      ],
    );
  }
}
