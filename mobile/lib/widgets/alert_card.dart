import 'package:flutter/material.dart';
import 'package:intl/intl.dart';

import '../core/theme/app_theme.dart';
import '../models/alert.dart';

class AlertCard extends StatelessWidget {
  const AlertCard({super.key, required this.alert});

  final DeviceAlert alert;

  @override
  Widget build(BuildContext context) {
    final color = alert.severity == 'critical'
        ? AppColors.error
        : alert.severity == 'warning'
            ? AppColors.warning
            : AppColors.primary;

    return Card(
      child: Padding(
        padding: const EdgeInsets.all(14),
        child: Row(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Icon(Icons.warning_amber_rounded, color: color, size: 22),
            const SizedBox(width: 12),
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    alert.alertType.replaceAll('_', ' ').toUpperCase(),
                    style: TextStyle(
                      color: color,
                      fontWeight: FontWeight.w700,
                      fontSize: 12,
                      letterSpacing: 0.6,
                    ),
                  ),
                  const SizedBox(height: 4),
                  Text(
                    alert.detail,
                    style: const TextStyle(color: AppColors.text, fontSize: 14),
                  ),
                  const SizedBox(height: 4),
                  Text(
                    '${alert.deviceId}  •  ${DateFormat('MMM d, HH:mm:ss').format(alert.createdAt)}',
                    style: const TextStyle(color: AppColors.secondaryText, fontSize: 12),
                  ),
                ],
              ),
            ),
          ],
        ),
      ),
    );
  }
}
