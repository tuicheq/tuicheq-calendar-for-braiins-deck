#!/usr/bin/env bash
# Build tuicheq-calendar-for-braiins-deck.nar in a bmc-main checkout, the way
# the Deck's own Nix widget build packages a widget.
#
#   widgets-wasm/date/tools/package.sh /path/to/bmc-main [output.nar]
#
# Check out the bmc-main tag of the firmware the Deck runs (for example
# v26.11): the Deck runs widgets built against its own or an older SDK.
#
# The SDK's include_svg! puts the small face's glyph outlines in the
# module's `bmc_assets_v1` section. `bmc-wasm-assets extract` moves them to
# lib/assets/ and strips that section: the Deck refuses to load a module
# that still has it.
set -euo pipefail

name=date
maintainer=tuicheq
here=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
bmc=$(cd "${1:?usage: $0 /path/to/bmc-main [output.nar]}" && pwd)
out=$(realpath -m "${2:-$PWD/tuicheq-calendar-for-braiins-deck.nar}")

dest="$bmc/widgets-wasm/$name"
if [ "$dest" != "$here" ]; then
    rm -rf "$dest"
    cp -r "$here" "$dest"
fi
if ! grep -q "\"$name\"" "$bmc/widgets-wasm/Cargo.toml"; then
    sed -i "s/^members = \[/members = [\n    \"$name\",/" "$bmc/widgets-wasm/Cargo.toml"
fi

# bmc-main's rust-toolchain.toml picks the toolchain, wasm target included.
cd "$bmc"
target="$bmc/widgets-wasm/target"
cargo build --release --manifest-path "$bmc/widgets-wasm/Cargo.toml" -p "$name" \
    --target wasm32-unknown-unknown
cargo build --release --manifest-path "$bmc/Cargo.toml" -p bmc-wasm-assets \
    --target-dir "$target"
assets_tool="$target/release/bmc-wasm-assets"
wasm_dir="$target/wasm32-unknown-unknown/release"

protocol_major=$(sed -n 's/^pub const PROTOCOL_VERSION: (u16, u16, u16) = (\([0-9]*\),.*/\1/p' \
    "$bmc/bmc-wasm-runtime/protocol/src/version.rs")
[ -n "$protocol_major" ] || { echo "cannot read PROTOCOL_VERSION" >&2; exit 1; }

stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
pkg="$stage/root/lib/bmc-widgets/$maintainer/$name"
mkdir -p "$pkg/bin" "$pkg/lib/wasm" "$pkg/assets"

"$assets_tool" extract \
    --input "$wasm_dir/$name.wasm" \
    --wasm-output "$pkg/lib/wasm/$name.wasm" \
    --asset-root "$pkg/lib/assets" \
    --artifact-root "$wasm_dir/deps"
"$assets_tool" verify-stripped --input "$pkg/lib/wasm/$name.wasm"

cp "$here/manifest.json" "$pkg/manifest.json"
cp "$here/assets/icon.svg" "$pkg/assets/icon.svg"
cat >"$pkg/bin/$name" <<EOF
#!/bin/sh
exec /run/current-profile/bin/bmc-wasm-thin-v$protocol_major \\
    --wasm "\${0%/*}/../lib/wasm/$name.wasm" \\
    --asset-root "\${0%/*}/../lib/assets" \\
    "\$@"
EOF
chmod 755 "$pkg/bin/$name"

nix-store --dump "$stage/root" >"$out"
echo "$out"
