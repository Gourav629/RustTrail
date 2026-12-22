import 'package:flutter/material.dart';
import 'package:intl/intl.dart';

import '../core/theme/app_theme.dart';
import '../models/device.dart';
import 'connection_indicator.dart';

class DeviceStatusCard extends StatelessWidget {
  const DeviceStatusCard({
    super.key,
    required this.device,
    this.onTap,
  });

  final Device device;
  final VoidCallback? onTap;

  @override
  Widget build(BuildContext context) {
    final lastSeen = device.lastSeenAt != null
        ? DateFormat('MMM d, HH:mm:ss').format(device.lastSeenAt!)
        : 'Never';

    return Card(
      child: InkWell(
        onTap: onTap,
        borderRadius: BorderRadius.circular(14),
        child: Padding(
          padding: const EdgeInsets.all(16),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Row(
                mainAxisAlignment: MainAxisAlignment.spaceBetween,
                children: [
                  Expanded(
                    child: Text(
                      device.name,
                      style: const TextStyle(
                        fontSize: 16,
                        fontWeight: FontWeight.w600,
                        color: AppColors.text,
                      ),
                    ),
                  ),
                  ConnectionIndicator(
                    label: device.online ? 'Online' : 'Offline',
                    color: device.online ? AppColors.primary : AppColors.error,
                    pulse: device.online,
                  ),
                ],
              ),
              const SizedBox(height: 6),
              Text(
                'ID: ${device.deviceId}  •  Sensor: ${device.sensorId}',
                style: const TextStyle(color: AppColors.secondaryText, fontSize: 13),
              ),
              const SizedBox(height: 10),
              Row(
                mainAxisAlignment: MainAxisAlignment.spaceBetween,
                children: [
                  Text(
                    'FW: ${device.firmwareVersion ?? "--"}',
                    style: const TextStyle(color: AppColors.secondaryText, fontSize: 12),
                  ),
                  Text(
                    device.rssiDbm != null ? '${device.rssiDbm} dBm' : 'RSSI --',
                    style: const TextStyle(color: AppColors.secondaryText, fontSize: 12),
                  ),
                  Text(
                    lastSeen,
                    style: const TextStyle(color: AppColors.secondaryText, fontSize: 12),
                  ),
                ],
              ),
            ],
          ),
        ),
      ),
    );
  }
}
