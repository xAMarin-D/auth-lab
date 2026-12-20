import '../domain/user.dart';

/// Acceso a la sesión que guarda el BFF.
abstract interface class SessionGateway {
  /// Devuelve `null` si no hay sesión abierta.
  Future<User?> currentUser();

  /// Cierra la sesión del BFF. Que ya estuviera cerrada no es un error.
  Future<void> logOut();
}

/// Lleva al navegador a iniciar sesión. Es una navegación completa, no una petición:
/// el proveedor necesita mostrar su propia página.
abstract interface class LoginNavigator {
  void goToLogin();
}

class GatewayException implements Exception {
  const GatewayException(this.message);

  final String message;

  @override
  String toString() => 'GatewayException: $message';
}
