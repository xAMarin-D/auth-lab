import 'package:material_ui/material_ui.dart';

import '../domain/session_state.dart';
import '../domain/user.dart';
import 'session_controller.dart';

class SessionPage extends StatelessWidget {
  const SessionPage({super.key, required this.controller});

  final SessionController controller;

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('Portal')),
      body: Center(
        child: ConstrainedBox(
          constraints: const BoxConstraints(maxWidth: 420),
          child: Padding(
            padding: const EdgeInsets.all(24),
            child: ListenableBuilder(
              listenable: controller,
              builder: (context, _) => _viewFor(controller.state),
            ),
          ),
        ),
      ),
    );
  }

  Widget _viewFor(SessionState state) => switch (state) {
    CheckingSession() => const Center(child: CircularProgressIndicator()),
    SignedOut(:final reason) => _SignedOutView(
      reason: reason,
      onLogIn: controller.logIn,
    ),
    SignedIn(:final user) => _ProfileView(user: user, controller: controller),
    SessionUnavailable() => _UnavailableView(
      busy: controller.busy,
      onRetry: controller.refresh,
    ),
  };
}

class _SignedOutView extends StatelessWidget {
  const _SignedOutView({required this.reason, required this.onLogIn});

  final SignOutReason reason;
  final VoidCallback onLogIn;

  @override
  Widget build(BuildContext context) {
    final notice = _noticeFor(reason);
    return Column(
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Text(
          'Bienvenido al Portal',
          style: Theme.of(context).textTheme.headlineSmall,
          textAlign: TextAlign.center,
        ),
        const SizedBox(height: 8),
        const Text(
          'Entrarás con tu cuenta del laboratorio. '
          'La contraseña la recibe Keycloak, nunca esta app.',
          textAlign: TextAlign.center,
        ),
        if (notice != null) ...[const SizedBox(height: 24), _Notice(notice)],
        const SizedBox(height: 24),
        FilledButton(onPressed: onLogIn, child: const Text('Entrar')),
      ],
    );
  }

  String? _noticeFor(SignOutReason reason) => switch (reason) {
    SignOutReason.notSignedIn => null,
    SignOutReason.loginFailed => 'No se pudo iniciar sesión. Intenta de nuevo.',
    SignOutReason.expired => 'Tu sesión expiró. Vuelve a entrar.',
    SignOutReason.loggedOut => 'Cerraste sesión.',
  };
}

class _ProfileView extends StatelessWidget {
  const _ProfileView({required this.user, required this.controller});

  final User user;
  final SessionController controller;

  @override
  Widget build(BuildContext context) {
    final busy = controller.busy;
    return Column(
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Card(
          child: ListTile(
            leading: const Icon(Icons.person),
            title: Text(user.displayName ?? 'Sin nombre'),
            subtitle: Text(user.email ?? 'Correo no verificado'),
          ),
        ),
        if (controller.logoutFailed) ...[
          const SizedBox(height: 16),
          const _Notice('No se pudo cerrar la sesión. Intenta de nuevo.'),
        ],
        const SizedBox(height: 24),
        OutlinedButton(
          onPressed: busy ? null : controller.refresh,
          child: const Text('Actualizar'),
        ),
        const SizedBox(height: 8),
        FilledButton(
          onPressed: busy ? null : controller.logOut,
          child: const Text('Cerrar sesión'),
        ),
      ],
    );
  }
}

class _UnavailableView extends StatelessWidget {
  const _UnavailableView({required this.busy, required this.onRetry});

  final bool busy;
  final VoidCallback onRetry;

  @override
  Widget build(BuildContext context) {
    return Column(
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        const _Notice('No se pudo conectar con el servidor.'),
        const SizedBox(height: 24),
        FilledButton(
          onPressed: busy ? null : onRetry,
          child: const Text('Reintentar'),
        ),
      ],
    );
  }
}

class _Notice extends StatelessWidget {
  const _Notice(this.message);

  final String message;

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    return Container(
      padding: const EdgeInsets.all(12),
      decoration: BoxDecoration(
        color: colors.secondaryContainer,
        borderRadius: BorderRadius.circular(8),
      ),
      child: Text(
        message,
        style: TextStyle(color: colors.onSecondaryContainer),
        textAlign: TextAlign.center,
      ),
    );
  }
}
