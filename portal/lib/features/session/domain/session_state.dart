import 'user.dart';

/// En qué punto está la sesión, visto desde la app.
sealed class SessionState {
  const SessionState();
}

final class CheckingSession extends SessionState {
  const CheckingSession();
}

final class SignedIn extends SessionState {
  const SignedIn(this.user);

  final User user;
}

final class SignedOut extends SessionState {
  const SignedOut(this.reason);

  final SignOutReason reason;
}

/// El BFF no respondió o respondió algo inesperado: no sabemos si hay sesión.
final class SessionUnavailable extends SessionState {
  const SessionUnavailable();
}

enum SignOutReason { notSignedIn, loginFailed, expired, loggedOut }
