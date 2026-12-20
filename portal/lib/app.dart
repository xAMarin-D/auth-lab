import 'package:material_ui/material_ui.dart';

import 'features/session/presentation/session_controller.dart';
import 'features/session/presentation/session_page.dart';

class PortalApp extends StatelessWidget {
  const PortalApp({super.key, required this.controller});

  final SessionController controller;

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'Portal',
      debugShowCheckedModeBanner: false,
      theme: ThemeData(colorSchemeSeed: Colors.indigo),
      home: SessionPage(controller: controller),
    );
  }
}
