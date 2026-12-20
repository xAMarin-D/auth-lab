#!/usr/bin/env bash
# Genera los secretos locales de Keycloak y del BFF. Nunca sobrescribe.
set -euo pipefail
cd "$(dirname "$0")"

for file in .env ../bff/.env; do
  if [[ -e "$file" ]]; then
    echo "Ya existe $file; no se cambió nada." >&2
    exit 1
  fi
done

random_secret() { openssl rand -hex "$1"; }

umask 077
bff_client_secret="$(random_secret 32)"

cat > .env <<EOF
# Consola de administración: http://localhost:8080/admin (usuario: admin)
KC_BOOTSTRAP_ADMIN_USERNAME=admin
KC_BOOTSTRAP_ADMIN_PASSWORD=$(random_secret 8)

# Contraseña de los usuarios de prueba "ana" y "beto"
DEMO_USER_PASSWORD=$(random_secret 8)

# Debe coincidir con OIDC_CLIENT_SECRET de bff/.env
BFF_CLIENT_SECRET=$bff_client_secret
EOF

cat > ../bff/.env <<EOF
OIDC_ISSUER=http://localhost:8080/realms/auth-lab
OIDC_CLIENT_ID=auth-lab-bff
OIDC_CLIENT_SECRET=$bff_client_secret
WEB_DIR=../portal/build/web
EOF

echo "Creados keycloak/.env y bff/.env"
