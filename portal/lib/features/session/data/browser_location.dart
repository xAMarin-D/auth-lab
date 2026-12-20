import 'package:web/web.dart' as web;

import '../application/ports.dart';

/// La barra de direcciones del navegador.
class BrowserLocation implements LoginNavigator {
  static const _loginPath = '/auth/login';
  static const _loginErrorParameter = 'login_error';

  @override
  void goToLogin() => web.window.location.assign(_loginPath);

  /// El BFF vuelve con `?login_error=1` si el inicio de sesión falla.
  /// Se quita de la URL para que recargar la página no repita el aviso.
  bool takeLoginFailure() {
    final url = Uri.base;
    if (!url.queryParameters.containsKey(_loginErrorParameter)) return false;
    web.window.history.replaceState(null, '', url.path);
    return true;
  }
}
