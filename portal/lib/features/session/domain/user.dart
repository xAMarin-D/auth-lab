/// Persona con sesión abierta, tal como la describe el BFF.
///
/// No trae identificador ni tokens: la app no los necesita y el BFF no los expone.
class User {
  const User({this.email, this.displayName});

  /// Solo llega si el proveedor lo verificó.
  final String? email;
  final String? displayName;
}
