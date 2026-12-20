# auth-lab

Laboratorio de autenticación: Flutter Web + BFF en Rust + Keycloak, con OAuth 2.0 / OIDC.

- [Roadmap](docs/ROADMAP.md): qué se construye y en qué orden
- [Guía para agentes](CLAUDE.md): arquitectura y reglas del proyecto

## Arquitectura

    navegador -> BFF (localhost:3000) -> Keycloak (localhost:8080)

Dentro del BFF, las dependencias apuntan hacia adentro:

    server -> adapters -> application -> domain

- `bff/crates/domain`: entidades y reglas. Sin frameworks.
- `bff/crates/application`: casos de uso y puertos (traits).
- `bff/crates/adapters`: HTTP (axum), OIDC, SQLite, reloj y tokens.
- `bff/crates/server`: configuración, composición y arranque.
- `keycloak/`: instalación, arranque y definición del realm.

Pendiente: `app` (Flutter Web).

## Primera vez

Todo corre dentro de Ubuntu (WSL2), con Rust, `build-essential` y Java 21. Desde PowerShell:

    wsl -d Ubuntu --cd C:\Users\alema\auth-lab

Y dentro de Ubuntu:

    bash keycloak/install.sh      # descarga Keycloak y verifica su hash
    bash keycloak/create-env.sh   # genera los secretos locales

## Ejecutar

En una terminal de Ubuntu:

    bash keycloak/start.sh

Y en otra, cuando Keycloak haya iniciado:

    cd bff
    export CARGO_TARGET_DIR=~/.cache/auth-lab-target   # compila más rápido en el disco de Linux
    cargo run

| Dirección | Qué es | Cuenta |
|---|---|---|
| <http://localhost:3000/auth/login> | Login de la app | `ana` (user) o `beto` (user y admin) |
| <http://localhost:3000/api/me> | Perfil de la sesión actual | |
| <http://localhost:8080/admin> | Consola de administración | `admin` |
| <http://localhost:8080/realms/auth-lab/account> | Consola de cuenta del usuario | `ana` o `beto` |

Las contraseñas están en `keycloak/.env`.

El realm se importa solo la primera vez. Para volver al estado inicial, detén Keycloak y borra su base de desarrollo, lo que **elimina los cambios hechos en la consola**:

    rm -r ~/opt/keycloak-*/data/h2

## Secretos

Se siguen las prácticas de [12-Factor](https://12factor.net/es/config): la configuración y los secretos llegan por variables de entorno, nunca por el código.

- Cada componente tiene un `.env.example` versionado, con los nombres de las variables y sin valores.
- El `.env` real lo genera `keycloak/create-env.sh` con valores aleatorios, y Git lo ignora.
- La CI de GitHub busca secretos en todo el historial con [gitleaks](https://github.com/gitleaks/gitleaks).
- Los tests generan sus propias claves al ejecutarse; el repositorio no contiene claves privadas.
- Si un secreto llega a publicarse, **cámbialo de inmediato**: borrarlo del repo no basta, porque sigue en el historial y en copias de terceros.

En producción, los secretos irían en un gestor como Vault o el de tu nube, no en archivos.

## Tests

Desde `bff/`. No necesitan internet ni Keycloak:

    cargo test --workspace
    cargo clippy --workspace --all-targets -- -D warnings

## Rutas del BFF

| Ruta | Qué hace |
|---|---|
| `GET /auth/login` | Redirige al proveedor |
| `GET /auth/callback` | Valida la respuesta y abre la sesión |
| `GET /api/me` | Perfil y token CSRF de la sesión |
| `POST /auth/logout` | Cierra la sesión del BFF; exige el encabezado `X-CSRF-Token` |

## Otro proveedor

El BFF habla OIDC estándar: basta cambiar `OIDC_ISSUER`, `OIDC_CLIENT_ID` y `OIDC_CLIENT_SECRET` en `bff/.env`, y registrar `http://localhost:3000/auth/callback` como URI de redirección en el proveedor.

## Licencia

[MIT](LICENSE)
