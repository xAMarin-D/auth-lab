#!/usr/bin/env bash
# Descarga Keycloak, verifica su integridad y lo instala en ~/opt.
set -euo pipefail
cd "$(dirname "$0")"
source ./version.sh

if [[ -d "$KEYCLOAK_HOME" ]]; then
  echo "Keycloak $KEYCLOAK_VERSION ya está instalado en $KEYCLOAK_HOME"
  exit 0
fi

archive="$(mktemp)"
trap 'rm -f "$archive"' EXIT

curl -fSL --silent --show-error -o "$archive" \
  "https://github.com/keycloak/keycloak/releases/download/$KEYCLOAK_VERSION/keycloak-$KEYCLOAK_VERSION.tar.gz"
echo "$KEYCLOAK_SHA256  $archive" | sha256sum --check --quiet

mkdir -p "$(dirname "$KEYCLOAK_HOME")"
tar -xzf "$archive" -C "$(dirname "$KEYCLOAK_HOME")"
echo "Keycloak $KEYCLOAK_VERSION instalado en $KEYCLOAK_HOME"
