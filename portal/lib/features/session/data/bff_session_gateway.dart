import 'dart:convert';

import 'package:http/http.dart' as http;

import '../application/ports.dart';
import '../domain/user.dart';

/// Habla con el BFF. La cookie de sesión la envía el navegador: esta clase no la ve.
class BffSessionGateway implements SessionGateway {
  BffSessionGateway(this._client, Uri baseUri)
    : _profileUri = baseUri.resolve('/api/me'),
      _logoutUri = baseUri.resolve('/auth/logout');

  static const _csrfHeader = 'X-CSRF-Token';

  final http.Client _client;
  final Uri _profileUri;
  final Uri _logoutUri;

  /// Solo en memoria: así desaparece al cerrar la pestaña.
  String? _csrfToken;

  @override
  Future<User?> currentUser() async {
    final response = await _send(() => _client.get(_profileUri));
    switch (response.statusCode) {
      case 200:
        return _readProfile(response.body);
      case 401:
        _csrfToken = null;
        return null;
      default:
        throw GatewayException('El BFF respondió ${response.statusCode}');
    }
  }

  @override
  Future<void> logOut() async {
    final response = await _send(
      () => _client.post(_logoutUri, headers: {_csrfHeader: ?_csrfToken}),
    );
    if (response.statusCode != 204 && response.statusCode != 401) {
      throw GatewayException('El BFF respondió ${response.statusCode}');
    }
    _csrfToken = null;
  }

  User _readProfile(String body) {
    final profile = _decode(body);
    if (profile case {
      'email': final String? email,
      'displayName': final String? displayName,
      'csrfToken': final String csrfToken,
    }) {
      _csrfToken = csrfToken;
      return User(email: email, displayName: displayName);
    }
    throw const GatewayException('El perfil no tiene el formato esperado');
  }

  Object? _decode(String body) {
    try {
      return jsonDecode(body);
    } on FormatException {
      throw const GatewayException('El perfil no es JSON válido');
    }
  }

  Future<http.Response> _send(Future<http.Response> Function() request) async {
    try {
      return await request();
    } on http.ClientException catch (error) {
      throw GatewayException(
        'No se pudo conectar con el BFF: ${error.message}',
      );
    }
  }
}
