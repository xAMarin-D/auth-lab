import 'package:flutter_test/flutter_test.dart';
import 'package:portal/app.dart';
import 'package:portal/features/session/application/begin_login.dart';
import 'package:portal/features/session/application/check_session.dart';
import 'package:portal/features/session/application/log_out.dart';
import 'package:portal/features/session/presentation/session_controller.dart';

import '../../../support/fakes.dart';

void main() {
  late FakeSessionGateway gateway;
  late FakeLoginNavigator navigator;
  late SessionController controller;

  setUp(() {
    gateway = FakeSessionGateway();
    navigator = FakeLoginNavigator();
    controller = SessionController(
      checkSession: CheckSession(gateway),
      logOut: LogOut(gateway),
      beginLogin: BeginLogin(navigator),
    );
  });

  Future<void> openApp(WidgetTester tester, {bool loginFailed = false}) async {
    await tester.pumpWidget(PortalApp(controller: controller));
    await controller.start(loginFailed: loginFailed);
    await tester.pump();
  }

  testWidgets('sin sesión ofrece entrar y lleva al login', (tester) async {
    await openApp(tester);

    await tester.tap(find.text('Entrar'));

    expect(navigator.visits, 1);
  });

  testWidgets('con sesión muestra el perfil', (tester) async {
    gateway.user = ana;

    await openApp(tester);

    expect(find.text('Ana Pérez'), findsOneWidget);
    expect(find.text('ana@auth-lab.local'), findsOneWidget);
  });

  testWidgets('avisa cuando el login falló', (tester) async {
    await openApp(tester, loginFailed: true);

    expect(find.textContaining('No se pudo iniciar sesión'), findsOneWidget);
  });

  testWidgets('cerrar sesión vuelve a la bienvenida', (tester) async {
    gateway.user = ana;
    await openApp(tester);

    await tester.tap(find.text('Cerrar sesión'));
    await tester.pump();

    expect(find.text('Cerraste sesión.'), findsOneWidget);
    expect(gateway.logoutCalls, 1);
  });

  testWidgets('si el cierre falla, la sesión sigue y se avisa', (tester) async {
    gateway
      ..user = ana
      ..rejectLogout = true;
    await openApp(tester);

    await tester.tap(find.text('Cerrar sesión'));
    await tester.pump();

    expect(find.text('Ana Pérez'), findsOneWidget);
    expect(find.textContaining('No se pudo cerrar la sesión'), findsOneWidget);
  });

  testWidgets('al actualizar, una sesión que desapareció se muestra expirada', (
    tester,
  ) async {
    gateway.user = ana;
    await openApp(tester);

    gateway.user = null;
    await tester.tap(find.text('Actualizar'));
    await tester.pump();

    expect(find.text('Tu sesión expiró. Vuelve a entrar.'), findsOneWidget);
  });

  testWidgets('si el BFF no responde, permite reintentar', (tester) async {
    gateway.unavailable = true;
    await openApp(tester);
    expect(find.text('No se pudo conectar con el servidor.'), findsOneWidget);

    gateway
      ..unavailable = false
      ..user = ana;
    await tester.tap(find.text('Reintentar'));
    await tester.pump();

    expect(find.text('Ana Pérez'), findsOneWidget);
  });
}
