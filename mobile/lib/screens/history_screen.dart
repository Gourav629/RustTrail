import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:intl/intl.dart';

import '../core/theme/app_theme.dart';
import '../models/sensor_data.dart';
import '../providers/auth_provider.dart';

class HistoryScreen extends ConsumerStatefulWidget {
  const HistoryScreen({super.key, required this.deviceId});
  final String? deviceId;

  @override
  ConsumerState<HistoryScreen> createState() => _HistoryScreenState();
}

class _HistoryScreenState extends ConsumerState<HistoryScreen> {
  String _range = 'day'; // hour, day, week, month, custom
  DateTimeRange? _customRange;
  Future<List<AggregatedReading>>? _future;

  @override
  void initState() {
    super.initState();
    _load();
  }

  @override
  void didUpdateWidget(covariant HistoryScreen oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.deviceId != widget.deviceId) _load();
  }

  void _load() {
    final id = widget.deviceId;
    if (id == null) return;
    final now = DateTime.now().toUtc();
    DateTime start;
    DateTime end = now;
    String bucket = 'hour';

    switch (_range) {
      case 'hour':
        start = now.subtract(const Duration(hours: 1));
        break;
      case 'week':
        start = now.subtract(const Duration(days: 7));
        bucket = 'day';
        break;
      case 'month':
        start = now.subtract(const Duration(days: 30));
        bucket = 'day';
        break;
      case 'custom':
        start = _customRange?.start.toUtc() ?? now.subtract(const Duration(days: 7));
        end = _customRange?.end.toUtc() ?? now;
        bucket = end.difference(start).inDays > 3 ? 'day' : 'hour';
        break;
      default:
        start = now.subtract(const Duration(days: 1));
    }

    setState(() {
      _future = ref
          .read(apiServiceProvider)
          .aggregatedTelemetry(id, bucket: bucket, start: start, end: end);
    });
  }

  Future<void> _pickCustom() async {
    final picked = await showDateRangePicker(
      context: context,
      firstDate: DateTime(2025),
      lastDate: DateTime.now(),
    );
    if (picked != null) {
      _customRange = picked;
      _range = 'custom';
      _load();
    }
  }

  @override
  Widget build(BuildContext context) {
    if (widget.deviceId == null) {
      return Scaffold(
        appBar: AppBar(title: const Text('History')),
        body: const Center(
          child: Text('Select a device first.', style: TextStyle(color: AppColors.secondaryText)),
        ),
      );
    }

    return Scaffold(
      appBar: AppBar(
        title: Text('History • ${widget.deviceId}'),
        actions: [
          IconButton(icon: const Icon(Icons.date_range), onPressed: _pickCustom),
        ],
      ),
      body: Column(
        children: [
          SingleChildScrollView(
            scrollDirection: Axis.horizontal,
            padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
            child: Row(
              children: ['hour', 'day', 'week', 'month'].map((r) {
                return Padding(
                  padding: const EdgeInsets.only(right: 8),
                  child: ChoiceChip(
                    label: Text(r.toUpperCase()),
                    selected: _range == r,
                    onSelected: (_) {
                      _range = r;
                      _load();
                    },
                  ),
                );
              }).toList(),
            ),
          ),
          Expanded(
            child: FutureBuilder<List<AggregatedReading>>(
              future: _future,
              builder: (ctx, snap) {
                if (snap.connectionState == ConnectionState.waiting) {
                  return const Center(child: CircularProgressIndicator());
                }
                if (snap.hasError) {
                  return const Center(
                    child: Text('Failed to load history.', style: TextStyle(color: AppColors.error)),
                  );
                }
                final items = snap.data ?? [];
                if (items.isEmpty) {
                  return const Center(
                    child: Text(
                      'No historical readings in this window.',
                      style: TextStyle(color: AppColors.secondaryText),
                    ),
                  );
                }
                return ListView.separated(
                  padding: const EdgeInsets.all(16),
                  itemCount: items.length,
                  separatorBuilder: (_, __) => const SizedBox(height: 8),
                  itemBuilder: (_, i) {
                    final row = items[i];
                    return Card(
                      child: Padding(
                        padding: const EdgeInsets.all(14),
                        child: Row(
                          mainAxisAlignment: MainAxisAlignment.spaceBetween,
                          children: [
                            Column(
                              crossAxisAlignment: CrossAxisAlignment.start,
                              children: [
                                Text(
                                  DateFormat('MMM d, HH:mm').format(row.bucket),
                                  style: const TextStyle(fontWeight: FontWeight.w600),
                                ),
                                Text(
                                  '${row.sampleCount} samples',
                                  style: const TextStyle(
                                      color: AppColors.secondaryText, fontSize: 12),
                                ),
                              ],
                            ),
                            Row(
                              children: [
                                _Stat('MIN', row.minValue),
                                const SizedBox(width: 14),
                                _Stat('AVG', row.avgValue, accent: true),
                                const SizedBox(width: 14),
                                _Stat('MAX', row.maxValue),
                              ],
                            ),
                          ],
                        ),
                      ),
                    );
                  },
                );
              },
            ),
          ),
        ],
      ),
    );
  }
}

class _Stat extends StatelessWidget {
  const _Stat(this.label, this.val, {this.accent = false});
  final String label;
  final double? val;
  final bool accent;

  @override
  Widget build(BuildContext context) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.end,
      children: [
        Text(label, style: const TextStyle(color: AppColors.secondaryText, fontSize: 10)),
        Text(
          val != null ? val!.toStringAsFixed(1) : '--',
          style: TextStyle(
            fontWeight: FontWeight.w700,
            color: accent ? AppColors.primary : AppColors.text,
          ),
        ),
      ],
    );
  }
}
