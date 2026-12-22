import 'package:flutter/material.dart';

import '../core/theme/app_theme.dart';

class ConnectionIndicator extends StatelessWidget {
  const ConnectionIndicator({
    super.key,
    required this.label,
    required this.color,
    this.pulse = false,
  });

  final String label;
  final Color color;
  final bool pulse;

  @override
  Widget build(BuildContext context) {
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 5),
      decoration: BoxDecoration(
        color: color.withValues(alpha: 0.14),
        borderRadius: BorderRadius.circular(20),
        border: Border.all(color: color.withValues(alpha: 0.45)),
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          _PulseDot(color: color, animate: pulse),
          const SizedBox(width: 6),
          Text(
            label,
            style: TextStyle(color: color, fontSize: 12, fontWeight: FontWeight.w600),
          ),
        ],
      ),
    );
  }
}

class _PulseDot extends StatefulWidget {
  const _PulseDot({required this.color, required this.animate});
  final Color color;
  final bool animate;

  @override
  State<_PulseDot> createState() => _PulseDotState();
}

class _PulseDotState extends State<_PulseDot> with SingleTickerProviderStateMixin {
  late final AnimationController _ctrl = AnimationController(
    vsync: this,
    duration: const Duration(milliseconds: 1100),
  );

  @override
  void initState() {
    super.initState();
    if (widget.animate) _ctrl.repeat(reverse: true);
  }

  @override
  void didUpdateWidget(covariant _PulseDot oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (widget.animate && !_ctrl.isAnimating) {
      _ctrl.repeat(reverse: true);
    } else if (!widget.animate && _ctrl.isAnimating) {
      _ctrl.stop();
      _ctrl.value = 1;
    }
  }

  @override
  void dispose() {
    _ctrl.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return FadeTransition(
      opacity: widget.animate
          ? Tween<double>(begin: 0.35, end: 1.0).animate(_ctrl)
          : const AlwaysStoppedAnimation(1.0),
      child: Container(
        width: 8,
        height: 8,
        decoration: BoxDecoration(color: widget.color, shape: BoxShape.circle),
      ),
    );
  }
}

Color sensorStatusColor(String status) {
  if (status == 'active') return AppColors.primary;
  if (status.startsWith('fault_')) return AppColors.error;
  if (status == 'motion_artifact' || status == 'no_signal' || status == 'warming_up') {
    return AppColors.warning;
  }
  return AppColors.secondaryText;
}

String sensorStatusLabel(String status) {
  switch (status) {
    case 'active':
      return 'Sensor Active';
    case 'no_signal':
      return 'No Signal';
    case 'motion_artifact':
      return 'Motion Artifact';
    case 'warming_up':
      return 'Warming Up';
    case 'fault_rail_low':
      return 'Fault: Rail Low';
    case 'fault_rail_high':
      return 'Fault: Rail High';
    case 'fault_flatline':
      return 'Fault: Flatline';
    case 'fault_out_of_range':
      return 'Fault: Out of Range';
    default:
      return 'Unavailable';
  }
}
