#!/usr/bin/env bash
set -e

# OmniAchievements Version Management Tool (v1.x Rust + SwiftUI + Decky)
# Version scheme: a.b.c
#   a: main architecture version (1 = Rust + Leptos + SwiftUI)
#   b: big feature updates
#   c: minor improvements & bug fixes

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VERSION_FILE="$ROOT_DIR/VERSION"

CURRENT_VERSION="$(cat "$VERSION_FILE" 2>/dev/null | tr -d '[:space:]')"
if [ -z "$CURRENT_VERSION" ]; then
  CURRENT_VERSION="1.0.0"
fi

IFS='.' read -r V_A V_B V_C <<< "$CURRENT_VERSION"
V_A=${V_A:-1}
V_B=${V_B:-0}
V_C=${V_C:-0}

ACTION="$1"

if [ -z "$ACTION" ]; then
  echo "Current Version: $CURRENT_VERSION (a=$V_A, b=$V_B, c=$V_C)"
  echo ""
  echo "Usage:"
  echo "  $0 minor      # Bump 'c' ($V_A.$V_B.$((V_C + 1)))"
  echo "  $0 big        # Bump 'b' ($V_A.$((V_B + 1)).0)"
  echo "  $0 main       # Bump 'a' ($((V_A + 1)).0.0)"
  echo "  $0 <a.b.c>    # Set exact version"
  exit 1
fi

case "$ACTION" in
  c|minor|patch) NEW_VERSION="$V_A.$V_B.$((V_C + 1))" ;;
  b|big)         NEW_VERSION="$V_A.$((V_B + 1)).0" ;;
  a|main|major)  NEW_VERSION="$((V_A + 1)).0.0" ;;
  *)
    if [[ "$ACTION" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
      NEW_VERSION="$ACTION"
    else
      echo "Error: Invalid version or action '$ACTION'."
      exit 1
    fi
    ;;
esac

echo "=========================================="
echo "Bumping OmniAchievements version:"
echo "  $CURRENT_VERSION  ->  $NEW_VERSION"
echo "=========================================="

# 1. VERSION
echo "$NEW_VERSION" > "$VERSION_FILE"

# 2. Root Cargo workspace (propagates to omni-shared, omni-server, omni-web, omni-decky-backend)
sed -i -E "s/^version = \"[^\"]+\"/version = \"$NEW_VERSION\"/" "$ROOT_DIR/Cargo.toml"

# 3. Decky plugin metadata & UI
sed -i -E "s/\"version\": \"[^\"]+\"/\"version\": \"$NEW_VERSION\"/" "$ROOT_DIR/decky-plugin/plugin.json"
sed -i -E "s/\"version\": \"[^\"]+\"/\"version\": \"$NEW_VERSION\"/" "$ROOT_DIR/decky-plugin/package.json"
sed -i -E "s/currentVersion, setCurrentVersion\] = useState\(\"[^\"]+\"\)/currentVersion, setCurrentVersion] = useState\(\"$NEW_VERSION\"\)/" "$ROOT_DIR/decky-plugin/src/index.tsx"

# 4. Native SwiftUI iOS XcodeGen manifest
sed -i -E "s/MARKETING_VERSION: \"[^\"]+\"/MARKETING_VERSION: \"$NEW_VERSION\"/" "$ROOT_DIR/ios/project.yml"

echo "✓ Updated all workspace, Decky, and SwiftUI iOS files to v$NEW_VERSION."
