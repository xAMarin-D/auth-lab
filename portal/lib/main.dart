import 'package:http/browser_client.dart';
import 'package:material_ui/material_ui.dart';

import 'app.dart';
import 'features/session/application/begin_login.dart';
import 'features/session/application/check_session.dart';
import 'features/session/application/log_out.dart';
import 'features/session/data/bff_session_gateway.dart';
import 'features/session/data/browser_location.dart';
import 'features/session/presentation/session_controller.dart';

/// Composición: el único lugar donde se conectan las piezas.
void main() {
  final gateway = BffSessionGateway(BrowserClient(), Uri.base);
  final location = BrowserLocation();
  final controller = SessionController(
    checkSession: CheckSession(gateway),
    logOut: LogOut(gateway),
    beginLogin: BeginLogin(location),
  );

  runApp(PortalApp(controller: controller));
  controller.start(loginFailed: location.takeLoginFailure());
}
