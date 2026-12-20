#!/usr/bin/env bash
# Inicia Keycloak en modo desarrollo. No usar así en producción.
set -euo pipefail
cd "$(dirname "$0")"
source ./version.sh

set -a
source ./.env
set +a

# El realm se importa solo si aún no existe: los cambios de la consola se conservan.
mkdir -p "$KEYCLOAK_HOME/data/import"
cp realm/auth-lab-realm.json "$KEYCLOAK_HOME/data/import/"

# WSL solo reenvía a Windows los puertos abiertos en IPv4.
export JAVA_OPTS_APPEND="-Djava.net.preferIPv4Stack=true"

exec "$KEYCLOAK_HOME/bin/kc.sh" start-dev \
  --import-realm \
  --http-host=127.0.0.1 \
  --http-port=8080 \
  --hostname=http://localhost:8080
