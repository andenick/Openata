#!/bin/sh
# Optional, only for signing in CI: puts our Apple certificates into a keychain of their own, which
# goes away with the machine. Wants MACOS_CERTIFICATES, a .p12 file as base64 text that holds
# "Developer ID Application" and "Developer ID Installer", and MACOS_CERTIFICATES_PASSWORD.
# Later steps find the certificates by CODESIGN_IDENTITY and INSTALLER_IDENTITY.
set -eu
umask 077
keychain=${RUNNER_TEMP:?}/signing.keychain-db
password=$(openssl rand -hex 24)
printf '%s' "$MACOS_CERTIFICATES" | openssl base64 -d -A >"$RUNNER_TEMP/certificates.p12"
trap 'rm -f "${RUNNER_TEMP:?}/certificates.p12"' EXIT

security create-keychain -p "$password" "$keychain"
security set-keychain-settings -lut 21600 "$keychain"
security unlock-keychain -p "$password" "$keychain"
security import "$RUNNER_TEMP/certificates.p12" -k "$keychain" -P "$MACOS_CERTIFICATES_PASSWORD" \
  -T /usr/bin/codesign -T /usr/bin/pkgbuild -T /usr/bin/productbuild
security set-key-partition-list -S apple-tool:,apple: -k "$password" "$keychain" >/dev/null
security list-keychains -d user -s "$keychain" $(security list-keychains -d user | tr -d '"')

# By fingerprint and not by name, so that nobody's name ends up in the log.
for pair in "CODESIGN_IDENTITY Application" "INSTALLER_IDENTITY Installer"; do
  print=$(security find-identity -v "$keychain" | sed -n "s/^ *[0-9]*) \([0-9A-F]*\) \"Developer ID ${pair#* }:.*/\1/p" | head -1)
  [ -n "$print" ] || { echo "The certificate file holds no valid \"Developer ID ${pair#* }\"."; exit 1; }
  echo "${pair% *}=$print" >>"$GITHUB_ENV"
done
