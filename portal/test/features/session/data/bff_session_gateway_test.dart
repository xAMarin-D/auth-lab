import 'dart:convert';

import 'package:flutter_test/flutter_test.dart';
import 'package:http/http.dart' as http;
import 'package:http/testing.dart';
import 'package:portal/features/session/application/ports.dart';
import 'package:portal/features/session/data/bff_session_gateway.dart';

final _base = Uri.parse('http://portal.test/');

/// Simula al BFF y registra las peticiones que recibe.
class _FakeBff {
  _FakeBff({
    this.profileStatus = 200,
    this.profileBody,
    this.logoutStatus = 204,
  });

  final int profileStatus;
  final String? profileBody;
  final int logoutStatus;
  final requests = <http.Request>[];

  late final client = MockClient((request) async {
    requests.add(request);
    return switch (request.url.path) {
      '/api/me' => http.Response(profileBody ?? _profile, profileStatus),
      '/auth/logout' => http.Response('', logoutStatus),
      _ => http.Response('', 404),
    };
  });

  BffSessionGateway gateway() => BffSessionGateway(client, _base);
}

final _profile = jsonEncode({
  'email': 'ana@auth-lab.local',
  'displayName': 'Ana Pérez',
  'csrfToken': 'csrf-de-prueba',
});

void main() {
  test('lee el perfil desde /api/me', () async {
    final user = await _FakeBff().gateway().currentUser();

    expect(user?.displayName, 'Ana Pérez');
    expect(user?.email, 'ana@auth-lab.local');
  });

  test('acepta un perfil sin correo verificado', () async {
    final bff = _FakeBff(
      profileBody: jsonEncode({
        'email': null,
        'displayName': null,
        'csrfToken': 'x',
      }),
    );

    final user = await bff.gateway().currentUser();

    expect(user, isNotNull);
    expect(user?.email, isNull);
  });

  test('un 401 significa que no hay sesión', () async {
    final user = await _FakeBff(profileStatus: 401).gateway().currentUser();

    expect(user, isNull);
  });

  test(
    'un error del BFF o una respuesta rara no se confunden con "sin sesión"',
    () async {
      for (final bff in [
        _FakeBff(profileStatus: 502),
        _FakeBff(profileBody: 'no es json'),
        _FakeBff(profileBody: jsonEncode({'email': 'sin csrf'})),
      ]) {
        expect(bff.gateway().currentUser(), throwsA(isA<GatewayException>()));
      }
    },
  );

  test(
    'el cierre de sesión envía el token CSRF recibido en el perfil',
    () async {
      final bff = _FakeBff();
      final gateway = bff.gateway();
      await gateway.currentUser();

      await gateway.logOut();

      final logout = bff.requests.last;
      expect(logout.method, 'POST');
      expect(logout.headers['X-CSRF-Token'], 'csrf-de-prueba');
    },
  );

  test('cerrar una sesión que ya expiró no es un error', () async {
    final gateway = _FakeBff(logoutStatus: 401).gateway();
    await gateway.currentUser();

    await expectLater(gateway.logOut(), completes);
  });

  test('si el BFF rechaza el cierre, se informa', () async {
    final gateway = _FakeBff(logoutStatus: 403).gateway();
    await gateway.currentUser();

    expect(gateway.logOut(), throwsA(isA<GatewayException>()));
  });

  test('una falla de red se informa como BFF no disponible', () async {
    final client = MockClient((_) => throw http.ClientException('sin red'));

    expect(
      BffSessionGateway(client, _base).currentUser(),
      throwsA(isA<GatewayException>()),
    );
  });
}
