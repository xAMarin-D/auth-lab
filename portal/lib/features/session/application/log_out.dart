import '../domain/session_state.dart';
import 'ports.dart';

/// Cierra la sesión del BFF. La de Keycloak sigue abierta hasta la fase 4.
class LogOut {
  const LogOut(this._gateway);

  final SessionGateway _gateway;

  /// Lanza [GatewayException] si no se pudo cerrar: la sesión sigue abierta.
  Future<SessionState> execute() async {
    await _gateway.logOut();
    return const SignedOut(SignOutReason.loggedOut);
  }
}
