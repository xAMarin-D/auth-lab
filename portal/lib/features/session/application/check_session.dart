import '../domain/session_state.dart';
import 'ports.dart';

/// Pregunta al BFF si hay sesión y explica por qué no, si no la hay.
class CheckSession {
  const CheckSession(this._gateway);

  final SessionGateway _gateway;

  Future<SessionState> execute({
    required SessionState previous,
    bool loginFailed = false,
  }) async {
    try {
      final user = await _gateway.currentUser();
      if (user != null) return SignedIn(user);
      return SignedOut(_reasonForNoSession(previous, loginFailed));
    } on GatewayException {
      return const SessionUnavailable();
    }
  }

  /// Si había sesión y ya no está, expiró o la cerraron desde otro lugar.
  SignOutReason _reasonForNoSession(SessionState previous, bool loginFailed) {
    if (previous is SignedIn) return SignOutReason.expired;
    if (loginFailed) return SignOutReason.loginFailed;
    return SignOutReason.notSignedIn;
  }
}
