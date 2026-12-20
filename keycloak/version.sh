# Versión fijada. Al actualizar, cambia también el hash publicado en GitHub.
KEYCLOAK_VERSION=26.8.3
# Es el checksum público de la descarga, no un secreto: gitleaks lo confunde con una API key.
KEYCLOAK_SHA256=93c1f35fe34d210332c54f16ce7feb6e01b4da456baa5d6700d18125b98e2641 # gitleaks:allow
KEYCLOAK_HOME="$HOME/opt/keycloak-$KEYCLOAK_VERSION"
