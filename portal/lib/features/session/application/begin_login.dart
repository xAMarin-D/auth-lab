import 'ports.dart';

class BeginLogin {
  const BeginLogin(this._navigator);

  final LoginNavigator _navigator;

  void execute() => _navigator.goToLogin();
}
