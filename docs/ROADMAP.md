# Roadmap

Meta: construir un pequeño ecosistema corporativo, con varias apps y distintos tipos de login sobre un mismo Keycloak.

                         ┌─ contraseña, TOTP, passkey
    Portal  → su BFF ─┐  │
    Reserva → su BFF ─┼─ Keycloak ─┼─ Google
    Script / CLI ─────┘  │
                         └─ "empresa socia" (OIDC y SAML)

Cada fase tiene tres partes: **construir**, **atacar** y un criterio de **listo**.

## Fase 0: base (lista)

- [x] BFF en Rust con arquitectura hexagonal, PKCE, `state`, `nonce` y CSRF
- [x] Keycloak local con realm, cliente y usuarios de prueba definidos en código
- [x] Login real de punta a punta con Keycloak

## Fase 1: conocer Keycloak (lista)

Sin programar. Se hace en la consola de administración.

- [x] Ubicar realm, cliente, usuarios, roles, grupos y sesiones
- [x] Crear un usuario con contraseña temporal y entrar con él
- [x] Activar el registro de eventos y encontrar un login fallido. Los eventos quedaron activos en el realm, por 7 días
- [x] Cerrar la sesión de un usuario desde la consola

**Atacar:** cambiar `redirect_uri` en la URL de login, quitar `code_challenge` y probar contraseñas hasta activar el bloqueo.

**Listo cuando:** puedas explicar qué es un realm, un cliente y un rol, y por qué cerrar la sesión en Keycloak no cierra la del BFF.

Resultados:

- `redirect_uri` ajena: Keycloak responde 400 y no redirige, porque no confía en ese destino.
- Sin `code_challenge`: Keycloak devuelve `invalid_request` a la redirect URI legítima y el BFF no crea sesión.
- Fuerza bruta: dos fallos con menos de un segundo de diferencia bloquean la cuenta por un minuto (*quick login check*); a ritmo humano, el bloqueo llega a los 30 fallos. Bloqueada, ni la contraseña correcta entra y el mensaje no lo revela. Cualquiera puede bloquear a otro a propósito: se mitiga con el límite por IP de la fase 8.
- Cerrar la sesión en Keycloak no cierra la del BFF: Keycloak solo participa al iniciar sesión, y después el BFF usa su propia sesión. Hasta la fase 4, que agrega el cierre por back-channel, la limitan la expiración por inactividad y la absoluta.

## Fase 2: app Flutter "Portal"

- [ ] Pantallas de inicio, perfil y cierre de sesión, servidas por el BFF
- [ ] Manejo de carga, error y sesión expirada

**Atacar:** buscar tokens desde la consola del navegador y llamar a `/auth/logout` sin el token CSRF.

**Listo cuando:** el flujo completo funcione en el navegador y JavaScript no pueda leer la sesión.

## Fase 3: perfilamiento

- [ ] Roles de Keycloak incluidos en el ID token y leídos por el BFF
- [ ] `Role` y `Permission` en el dominio; verificación en los casos de uso
- [ ] Vista de administración visible solo para `admin`

**Atacar:** llamar directo a una ruta de administración como `ana`, y quitarle el rol a `beto` con su sesión abierta.

**Listo cuando:** un usuario sin permiso reciba 403 aunque modifique la app, y esté decidido cuánto tarda en aplicarse un cambio de rol.

## Fase 4: segunda app y SSO

- [ ] App "Reserva" con su propio BFF y su propio cliente en Keycloak
- [ ] Extraer lo común entre ambos BFF solo si la repetición es real
- [ ] Cierre de sesión único: desde la app y por back-channel

**Atacar:** usar en una app el ID token o la cookie emitidos para la otra.

**Listo cuando:** entrar en Portal permita usar Reserva sin contraseña, y salir de una cierre ambas.

## Fase 5: logins más fuertes

- [ ] Segundo factor con TOTP
- [ ] Passkeys, sin contraseña
- [ ] Autenticación reforzada (step-up) antes de una acción sensible

**Atacar:** reutilizar un código TOTP y saltarse el step-up llamando directo a la API.

**Listo cuando:** la acción sensible exija un segundo factor verificado por el BFF, no por Flutter.

## Fase 6: federación

- [ ] Un segundo realm que actúe como "empresa socia", conectado por OIDC
- [ ] La misma conexión por SAML, para comparar
- [ ] Google como proveedor externo (requiere credenciales gratuitas de Google Cloud)

**Atacar:** crear en la empresa socia una cuenta con el correo de `ana` e intentar tomar la suya.

**Listo cuando:** cada origen entre por Keycloak sin cambiar el BFF, y esté definida una política segura para vincular cuentas.

## Fase 7: accesos sin navegador

- [ ] Servicio a servicio con Client Credentials
- [ ] Herramienta de terminal con Device Authorization Flow
- [ ] API que valide access tokens: firma, emisor, audiencia y alcance

**Atacar:** enviar a la API un token vencido, uno de otra audiencia y un ID token en vez de un access token.

**Listo cuando:** puedas elegir el flujo correcto para una web, un servicio y un dispositivo.

## Fase 8: hacia producción

- [ ] Límite de intentos por IP y limpieza de sesiones abandonadas
- [ ] HTTPS, PostgreSQL y Keycloak en modo producción
- [ ] Administrador permanente con MFA, en reemplazo del temporal
- [ ] Auditoría, respaldos y rotación de claves y secretos
- [ ] Revisión contra OWASP ASVS

**Listo cuando:** exista una lista de riesgos conocidos y una forma probada de restaurar el sistema.
