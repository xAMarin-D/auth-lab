import 'package:flutter_test/flutter_test.dart';
import 'package:portal/features/session/application/begin_login.dart';
import 'package:portal/features/session/application/check_session.dart';
import 'package:portal/features/session/application/log_out.dart';
import 'package:portal/features/session/application/ports.dart';
import 'package:portal/features/session/domain/session_state.dart';

import '../../../support/fakes.dart';

void main() {
  late FakeSessionGateway gateway;

  setUp(() => gateway = FakeSessionGateway());

  group('CheckSession', () {
    test('con sesión devuelve el usuario', () async {
      gateway.user = ana;

      final state = await CheckSession(gateway)
          .execute(previous: const CheckingSession());

      expect(state, isA<SignedIn>().having((s) => s.user, 'user', ana));
    });

    test('sin sesión al abrir la app no muestra aviso', () async {
      final state = await CheckSession(gateway)
          .execute(previous: const CheckingSession());

      expect(_reason(state), SignOutReason.notSignedIn);
    });

    test('si la sesión desaparece mientras se usaba, expiró', () async {
      final state = await CheckSession(gateway)
          .execute(previous: const SignedIn(ana));

      expect(_reason(state), SignOutReason.expired);
    });

    test('informa el login fallido que avisó el BFF', () async {
      final state = await CheckSession(gateway)
          .execute(previous: const CheckingSession(), loginFailed: true);

      expect(_reason(state), SignOutReason.loginFailed);
    });

    test('si el BFF no responde, no inventa un estado', () async {
      gateway.unavailable = true;

      final state = await CheckSession(gateway)
          .execute(previous: const SignedIn(ana));

      expect(state, isA<SessionUnavailable>());
    });
  });

  group('LogOut', () {
    test('cierra la sesión del BFF', () async {
      gateway.user = ana;

      final state = await LogOut(gateway).execute();

      expect(_reason(state), SignOutReason.loggedOut);
      expect(gateway.user, isNull);
    });

    test('si el BFF lo rechaza, falla y la sesión sigue abierta', () async {
      gateway
        ..user = ana
        ..rejectLogout = true;

      expect(LogOut(gateway).execute(), throwsA(isA<GatewayException>()));
      expect(gateway.user, ana);
    });
  });

  test('BeginLogin lleva al navegador a iniciar sesión', () {
    final navigator = FakeLoginNavigator();

    BeginLogin(navigator).execute();

    expect(navigator.visits, 1);
  });
}

SignOutReason? _reason(SessionState state) =>
    state is SignedOut ? state.reason : null;
