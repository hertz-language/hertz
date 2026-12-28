#!/usr/bin/env sh
set -eu

REPOSITORY="hertz-language/hertz"
VERSION="${1:-latest}"
INSTALL_DIR="${HERTZ_INSTALL_DIR:-${HOME}/.local/bin}"

case "$(uname -s)" in
  Linux) ;;
  *) echo "This installer supports Linux only." >&2; exit 1 ;;
esac

case "$(uname -m)" in
  x86_64|amd64)
    if [ -e /lib/ld-musl-x86_64.so.1 ] || [ -e /lib64/ld-musl-x86_64.so.1 ] || (ldd --version 2>&1 | grep -qi musl); then
      ASSET="hz-linux-x86_64-musl.tar.gz"
    else
      ASSET="hz-linux-x86_64.tar.gz"
    fi
    ;;
  aarch64|arm64)
    if ldd --version 2>&1 | grep -qi musl; then
      echo "Linux ARM64 musl is not currently a published Hertz target; use a glibc-based distribution." >&2
      exit 1
    fi
    ASSET="hz-linux-aarch64.tar.gz"
    ;;
  *) echo "Unsupported Linux architecture: $(uname -m). Supported release targets: x86_64 and aarch64 (glibc)." >&2; exit 1 ;;
esac

if [ "$VERSION" = "latest" ]; then
  RELEASE_JSON="$(curl --fail --silent --show-error --location "https://api.github.com/repos/$REPOSITORY/releases/latest")"
  VERSION="$(printf '%s\n' "$RELEASE_JSON" | sed -n '/"tag_name":/{s/.*"tag_name":[[:space:]]*"\([^"]*\)".*/\1/p;q;}')"
fi
case "$VERSION" in
  v*) TAG="$VERSION" ;;
  *) TAG="v$VERSION" ;;
esac

BASE_URL="https://github.com/$REPOSITORY/releases/download/$TAG"
TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT INT TERM
ARCHIVE="$TMP_DIR/$ASSET"
CHECKSUM="$ARCHIVE.sha256"

curl --fail --silent --show-error --location --retry 3 "$BASE_URL/$ASSET" --output "$ARCHIVE"
curl --fail --silent --show-error --location --retry 3 "$BASE_URL/$ASSET.sha256" --output "$CHECKSUM"

if command -v sha256sum >/dev/null 2>&1; then
  (cd "$TMP_DIR" && sha256sum --check "$(basename "$CHECKSUM")")
elif command -v shasum >/dev/null 2>&1; then
  EXPECTED="$(awk '{print $1}' "$CHECKSUM")"
  ACTUAL="$(shasum -a 256 "$ARCHIVE" | awk '{print $1}')"
  [ "$EXPECTED" = "$ACTUAL" ] || { echo "SHA-256 verification failed." >&2; exit 1; }
else
  echo "sha256sum or shasum is required to verify the release." >&2
  exit 1
fi

mkdir -p "$TMP_DIR/extracted" "$INSTALL_DIR"
tar -xzf "$ARCHIVE" -C "$TMP_DIR/extracted"
test -x "$TMP_DIR/extracted/hz" || chmod +x "$TMP_DIR/extracted/hz"
VERSION_OUTPUT="$("$TMP_DIR/extracted/hz" --version)"
EXPECTED_VERSION="$(printf '%s' "$TAG" | sed 's/^v//')"
case "$VERSION_OUTPUT" in
  *"$EXPECTED_VERSION"*) ;;
  *) echo "Downloaded CLI version does not match requested release $TAG: $VERSION_OUTPUT" >&2; exit 1 ;;
esac
printf '%s\n' "$VERSION_OUTPUT"
cp "$TMP_DIR/extracted/hz" "$INSTALL_DIR/hz"
chmod 0755 "$INSTALL_DIR/hz"

case ":$PATH:" in
  *":$INSTALL_DIR:"*) ;;
  *) echo "Add $INSTALL_DIR to PATH, for example: export PATH=\"$INSTALL_DIR:$PATH\"" ;;
esac

echo "Installed Hertz $TAG to $INSTALL_DIR/hz"
