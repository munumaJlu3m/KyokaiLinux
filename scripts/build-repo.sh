set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
REPO_OUT="$REPO_ROOT/out/repo/x86_64"

mkdir -p "$REPO_OUT"
rm -f "$REPO_OUT"/*.pkg.tar.zst "$REPO_OUT"/kyokai.db* "$REPO_OUT"/kyokai.files*

(
    cd "$REPO_ROOT/repo"
    PKGDEST="$REPO_OUT" makepkg -f --noconfirm --nodeps
)

repo-add "$REPO_OUT/kyokai.db.tar.gz" "$REPO_OUT"/*.pkg.tar.zst
echo "Built custom repo in $REPO_OUT"
ls -lh "$REPO_OUT"
