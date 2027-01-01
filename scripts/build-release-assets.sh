set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT_DIR="${OUT_DIR:-$REPO_ROOT/out}"

mkdir -p "$OUT_DIR"

VERSION="$(awk -F'"' '/^version = / { print $2; exit }' "$REPO_ROOT/installer/Cargo.toml")"
if [ -z "$VERSION" ]; then
    echo "Could not determine version from installer/Cargo.toml"
    exit 1
fi

if [ ! -f "$REPO_ROOT/installer/target/release/kyokai-ctl" ]; then
    (cd "$REPO_ROOT/installer" && cargo build --release --bin kyokai-ctl)
fi

cp "$REPO_ROOT/installer/target/release/kyokai-ctl" "$OUT_DIR/kyokai-ctl"
chmod 755 "$OUT_DIR/kyokai-ctl"

printf '%s\n' "$VERSION" > "$OUT_DIR/kyokai-version.txt"

tar -C "$REPO_ROOT" -czf "$OUT_DIR/kyokai-configs.tar.gz" system

(
    cd "$OUT_DIR"
    sha256sum kyokai-ctl kyokai-configs.tar.gz > kyokai-update-manifest.sha256
)

echo "Built release update assets for v$VERSION in $OUT_DIR"
ls -lh "$OUT_DIR/kyokai-ctl" "$OUT_DIR/kyokai-configs.tar.gz" "$OUT_DIR/kyokai-version.txt" "$OUT_DIR/kyokai-update-manifest.sha256"
