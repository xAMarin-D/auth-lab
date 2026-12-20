import 'package:material_ui/material_ui.dart';

import '../application/begin_login.dart';
import '../application/check_session.dart';
import '../application/log_out.dart';
import '../application/ports.dart';
import '../domain/session_state.dart';

/// Une la pantalla con los casos de uso. No decide nada por su cuenta.
class SessionController extends ChangeNotifier {
  SessionController({
    required this._checkSession,
    required this._logOut,
    required this._beginLogin,
  });

  final CheckSession _checkSession;
  final LogOut _logOut;
  final BeginLogin _beginLogin;

  SessionState _state = const CheckingSession();
  bool _busy = false;
  bool _logoutFailed = false;

  SessionState get state => _state;

  /// Hay una petición en curso: los botones se desactivan para no repetirla.
  bool get busy => _busy;

  bool get logoutFailed => _logoutFailed;

  Future<void> start({bool loginFailed = false}) => _run(
    () => _checkSession.execute(previous: _state, loginFailed: loginFailed),
  );

  Future<void> refresh() => _run(() => _checkSession.execute(previous: _state));

  void logIn() => _beginLogin.execute();

  Future<void> logOut() async {
    try {
      await _run(_logOut.execute);
    } on GatewayException {
      _logoutFailed = true;
      notifyListeners();
    }
  }

  Future<void> _run(Future<SessionState> Function() action) async {
    _busy = true;
    _logoutFailed = false;
    notifyListeners();
    try {
      _state = await action();
    } finally {
      _busy = false;
      notifyListeners();
    }
  }
}
