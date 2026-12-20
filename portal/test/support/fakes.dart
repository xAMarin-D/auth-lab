import 'package:portal/features/session/application/ports.dart';
import 'package:portal/features/session/domain/user.dart';

/// Un BFF en memoria: guarda si hay sesión y puede simular fallas.
class FakeSessionGateway implements SessionGateway {
  User? user;
  bool unavailable = false;
  bool rejectLogout = false;
  int logoutCalls = 0;

  @override
  Future<User?> currentUser() async {
    if (unavailable) throw const GatewayException('sin conexión');
    return user;
  }

  @override
  Future<void> logOut() async {
    logoutCalls++;
    if (rejectLogout) throw const GatewayException('rechazado');
    user = null;
  }
}

class FakeLoginNavigator implements LoginNavigator {
  int visits = 0;

  @override
  void goToLogin() => visits++;
}

const ana = User(email: 'ana@auth-lab.local', displayName: 'Ana Pérez');
