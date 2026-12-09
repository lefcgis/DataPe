#!/usr/bin/env bash
# Compila DataPe y arma el paquete dist/datape-<versión>.rgplugin (plugin.json + plugin.wasm).
# Uso (desde la carpeta del plugin):  ./scripts/empaquetar.sh
set -euo pipefail
cd "$(dirname "$0")/.."

python3 scripts/generar_manifiesto.py
cargo test --quiet
cargo build --release --target wasm32-unknown-unknown

version=$(python3 -c 'import json; print(json.load(open("plugin.json"))["version"])')
rm -rf pkg && mkdir -p pkg dist
cp plugin.json pkg/
cp target/wasm32-unknown-unknown/release/datape.wasm pkg/plugin.wasm

paquete="dist/datape-${version}.rgplugin"
rm -f "$paquete"
python3 - "$paquete" <<'EOF'
import sys, zipfile
with zipfile.ZipFile(sys.argv[1], "w", zipfile.ZIP_DEFLATED) as z:
    for n in ("plugin.json", "plugin.wasm"):
        z.write(f"pkg/{n}", n)
EOF
sha256sum "$paquete"
echo "Listo: $paquete  (para probar sin empaquetar, carga la carpeta pkg/ en RustGIS)"
