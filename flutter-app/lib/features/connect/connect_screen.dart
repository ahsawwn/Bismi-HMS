import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/widgets/auth_layout.dart';
import 'server_probe.dart';
import 'server_url.dart';

enum _Test { idle, testing, ok, failed }

class ConnectScreen extends ConsumerStatefulWidget {
  const ConnectScreen({super.key});

  @override
  ConsumerState<ConnectScreen> createState() => _ConnectScreenState();
}

class _ConnectScreenState extends ConsumerState<ConnectScreen> {
  final _address = TextEditingController();
  _Test _test = _Test.idle;
  String? _url;
  String? _error;

  @override
  void dispose() {
    _address.dispose();
    super.dispose();
  }

  void _edited(String _) => setState(() {
    _test = _Test.idle;
    _error = null;
  });

  Future<void> _runTest() async {
    final url = serverUrlFromInput(_address.text);
    if (url == null) {
      setState(() => _error = 'Use an address such as 192.168.1.10:3777');
      return;
    }
    setState(() {
      _test = _Test.testing;
      _error = null;
    });
    final ok = await ref.read(serverProbeProvider)(url);
    if (!mounted || serverUrlFromInput(_address.text) != url) return;
    setState(() {
      _url = url;
      _test = ok ? _Test.ok : _Test.failed;
      _error = ok ? null : 'No hospital server answered at $url';
    });
  }

  @override
  Widget build(BuildContext context) {
    final testing = _test == _Test.testing;
    final connected = _test == _Test.ok;
    final scheme = Theme.of(context).colorScheme;
    return AuthLayout(
      title: 'Connect to the hospital server',
      children: [
        TextField(
          controller: _address,
          keyboardType: TextInputType.url,
          autocorrect: false,
          enabled: !testing,
          onChanged: _edited,
          onSubmitted: (_) => _runTest(),
          decoration: InputDecoration(
            labelText: 'Server address',
            hintText: '192.168.1.10:3777',
            errorText: _error,
            errorMaxLines: 3,
          ),
        ),
        if (connected)
          Row(
            children: [
              Icon(Icons.check_circle, color: scheme.primary),
              const SizedBox(width: 8),
              Expanded(child: Text('Connected to $_url')),
            ],
          ),
        OutlinedButton(
          onPressed: testing ? null : _runTest,
          child: Text(testing ? 'Testing…' : 'Test connection'),
        ),
        FilledButton(
          onPressed: connected
              ? () => ref.read(serverUrlProvider.notifier).save(_url!)
              : null,
          child: const Text('Continue'),
        ),
      ],
    );
  }
}
