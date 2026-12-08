import 'dart:async';

import 'package:flutter/material.dart';

/// A text field that saves as you type, after a short quiet time, and once
/// more when it goes away; there is no Save button (plan.md §15.4 drafts).
class AutosaveTextField extends StatefulWidget {
  /// Creates the field.
  const AutosaveTextField({
    super.key,
    required this.initialText,
    required this.onSave,
    required this.label,
    this.maxLines = 1,
    this.delay = const Duration(milliseconds: 500),
  });

  /// Text when the field appears.
  final String initialText;

  /// Called with the text after a pause in typing and when the field closes.
  final ValueChanged<String> onSave;

  /// Label of the field.
  final String label;

  /// Lines; `null` grows with the text.
  final int? maxLines;

  /// Quiet time before saving.
  final Duration delay;

  @override
  State<AutosaveTextField> createState() => _AutosaveTextFieldState();
}

class _AutosaveTextFieldState extends State<AutosaveTextField> {
  late final TextEditingController _controller = TextEditingController(
    text: widget.initialText,
  );
  Timer? _timer;
  bool _dirty = false;

  void _changed(String _) {
    _dirty = true;
    _timer?.cancel();
    _timer = Timer(widget.delay, _save);
  }

  void _save() {
    _timer?.cancel();
    if (!_dirty) return;
    _dirty = false;
    widget.onSave(_controller.text);
  }

  @override
  void dispose() {
    _save();
    _controller.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => TextField(
    controller: _controller,
    onChanged: _changed,
    minLines: 1,
    maxLines: widget.maxLines,
    decoration: InputDecoration(labelText: widget.label),
  );
}
