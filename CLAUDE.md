# Guía para agentes

Laboratorio para aprender autenticación: Flutter Web, BFF en Rust y Keycloak.
El objetivo es **entender**, no solo que funcione. Explica el porqué de cada decisión, en español.

- Cómo ejecutar el proyecto: `README.md`
- Qué construir y en qué orden: `docs/ROADMAP.md`. Avanza una fase a la vez y no adelantes trabajo de otras.

## Arquitectura

Hexagonal. Las dependencias apuntan siempre hacia adentro:

    server -> adapters -> application -> domain

| Crate | Contiene | No puede |
|---|---|---|
| `domain` | Entidades y reglas puras | Usar async, E/S, HTTP, SQL o frameworks |
| `application` | Casos de uso y puertos (traits) | Conocer un adaptador concreto |
| `adapters` | Implementaciones de los puertos y HTTP | Contener reglas de negocio |
| `server` | Configuración, composición y arranque | Contener lógica |

- Cada acción del usuario es un caso de uso con un método `execute`.
- Los handlers HTTP solo traducen: petición -> caso de uso -> respuesta.
- Las piezas se conectan únicamente en `server/src/composition.rs`.
- Los permisos se verifican en la capa de aplicación, no solo en la ruta ni en Flutter.
- Nada fuera de `keycloak/` y de la configuración debe depender de Keycloak: el BFF habla OIDC estándar.
- Flutter sigue las mismas capas por funcionalidad: `domain`, `application`, `data`, `presentation`.

## Código limpio

- Código en inglés; comentarios, errores y documentación en español.
- Nombres que expresen intención. Funciones cortas, con una sola responsabilidad.
- Comenta el **porqué**, nunca lo que el código ya dice.
- La solución más simple que cumpla la fase actual. Sin abstracciones "por si acaso".
- Sin código muerto, comentado ni duplicado.
- Los errores se modelan con tipos. Nada de `unwrap` fuera de los tests; `expect` solo si continuar es imposible, con su motivo.
- Antes de agregar una dependencia, justifica por qué hace falta.

## Seguridad

- Nunca escribas secretos en el código, los logs, la documentación ni el chat. Van en `.env`, que está ignorado por Git.
- Los tokens del proveedor nunca llegan al navegador. La sesión va en una cookie `HttpOnly`.
- Envuelve los valores sensibles en `SecretToken` y guarda solo el hash de los tokens de cookie.
- El usuario se identifica por `issuer` + `subject`, nunca por su correo.
- Toda operación que cambie estado exige el token CSRF.
- No inventes criptografía ni protocolos: usa librerías mantenidas.
- No debilites un control de seguridad para que pase un test o una demo.
- Los ataques se prueban solo contra este entorno local.

## Tests

- Cada caso de uso se prueba con adaptadores en memoria; cada adaptador, contra su tecnología real.
- Cada control de seguridad tiene un test que intenta romperlo, con el prefijo `attack_`.
- Los tests no dependen de internet, de credenciales ni de un Keycloak encendido.
- Un error corregido deja un test que lo reproduce.

Antes de dar algo por terminado, desde `bff/` dentro de Ubuntu (WSL2), no en Windows:

    cargo fmt --all --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace

Informa los resultados tal como salieron. Si algo no se probó, dilo.

## Git

- Haz commits o push solo cuando se pida.
- **Sin coautores ni atribuciones a IA** en commits ni pull requests: nada de `Co-Authored-By` ni "Generated with".
- Formato Conventional Commits, en español y en imperativo: `feat(bff): agrega roles de usuario`.
- Un commit por cambio lógico, con los tests en verde.
- Revisa el diff antes de confirmar: ni `.env`, ni bases de datos, ni archivos generados.

## Entorno

- Rust y Keycloak corren en Ubuntu (WSL2) porque Smart App Control bloquea en Windows los binarios sin firma. No propongas desactivarlo. Flutter corre en Windows.
- `keycloak/realm/auth-lab-realm.json` es la fuente de verdad del realm. Un cambio hecho en la consola que deba conservarse se lleva a ese archivo, sin secretos.
- Al terminar una fase, actualiza `docs/ROADMAP.md` y `README.md`.
