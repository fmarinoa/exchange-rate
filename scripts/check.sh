#!/bin/sh
# Check sin red: xr (cálculo, --oneline, respuesta y uso inválidos) y record.sh (alerta, dedup, fila inválida).
set -eu
cd "$(dirname "$0")"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
# config de `xr setup` aislada: nunca toca ~/.config ni hereda XR_URL del shell
export XDG_CONFIG_HOME="$tmp/cfg"
unset XR_URL
fail() { echo "FAIL: $1" >&2; exit 1; }
# binario del código actual, no el xr instalado en PATH (puede estar viejo)
cargo build --release -q || fail "build"
xr=../target/release/xr

printf '21/11/2026|3.447|3.453|\n' > "$tmp/ok.txt"
printf '<html>error</html>\n' > "$tmp/bad.txt"
ok() { XR_URL="file://$tmp/ok.txt" "$xr" "$@"; }

out=$(ok)
echo "$out" | grep -q '^100.00 USD -> 344.70 PEN$' || fail "USD -> PEN con monto por defecto"
echo "$out" | grep -q '^100.00 PEN -> 28.96 USD$' || fail "PEN -> USD con monto por defecto"
ok --simulate 250.50 | grep -q '^250.50 USD -> 863.47 PEN$' || fail "--simulate 250.50"
[ "$(ok --oneline)" = "21/11/2026,3.447,3.453" ] || fail "--oneline"

code=0; XR_URL="file://$tmp/bad.txt" "$xr" 2>/dev/null || code=$?
[ "$code" -eq 1 ] || fail "respuesta inválida debe salir con 1 (salió $code)"

# $a sin comillas a propósito: cada caso son varios argumentos
for a in '--simulate abc' '--simulate 0' '--simulate' '100' '--oneline --simulate 5' '--oneline setup'; do
  code=0; ok $a 2>/dev/null || code=$?
  [ "$code" -eq 2 ] || fail "'xr $a' debe salir con 2 (salió $code)"
done

cfg=$tmp/cfg/xr/url
"$xr" setup --url "file://$tmp/ok.txt" > /dev/null
[ "$("$xr" --oneline)" = "21/11/2026,3.447,3.453" ] || fail "xr usa la URL de setup --url"
code=0; XR_URL="file://$tmp/bad.txt" "$xr" 2>/dev/null || code=$?
[ "$code" -eq 1 ] || fail "XR_URL del entorno debe ganar a la URL guardada (salió $code)"
echo | "$xr" setup > /dev/null 2>&1
[ "$(cat "$cfg")" = "file://$tmp/ok.txt" ] || fail "setup interactivo: Enter vacío mantiene la URL"
echo "file://$tmp/bad.txt" | "$xr" setup > /dev/null 2>&1
[ "$(cat "$cfg")" = "file://$tmp/bad.txt" ] || fail "setup interactivo guarda la URL"
code=0; echo 'ftp://x' | "$xr" setup > /dev/null 2>&1 || code=$?
[ "$code" -eq 2 ] || fail "setup interactivo con URL inválida debe salir con 2 (salió $code)"
for a in '--url ftp://x' '--url https://' '--url http://x --default'; do
  code=0; "$xr" setup $a 2>/dev/null || code=$?
  [ "$code" -eq 2 ] || fail "'xr setup $a' debe salir con 2 (salió $code)"
done
"$xr" setup --default > /dev/null
[ ! -e "$cfg" ] || fail "setup --default borra la config"

row=21/11/2026,3.447,3.453
out=$(./record.sh "$row" "$tmp/h.csv")
if echo "$out" | grep -q ALERTA; then fail "sin alerta con menos de 20 filas"; fi
./record.sh "$row" "$tmp/h.csv" > /dev/null
[ "$(cat "$tmp/h.csv")" = "sunat_date,buy,sell
$row" ] || fail "CSV con header + 1 fila tras 2 corridas"

# 20 filas con sell 3.500, la última con sell $1
win() {
  awk -v low="$1" 'BEGIN { print "sunat_date,buy,sell"
    for (i = 1; i <= 20; i++) printf "%02d/10/2026,3.490,%s\n", i, (i == 20 ? low : "3.500") }' > "$tmp/w.csv"
  ./record.sh "$row" "$tmp/w.csv"
}
out=$(win 3.500)
echo "$out" | grep -q '^ALERTA: venta 3.453 < mín 20 días 3.500$' || fail "alerta si venta < mín 20 días"
out=$(win 3.400)
if echo "$out" | grep -q ALERTA; then fail "sin alerta si venta >= mín 20 días"; fi

code=0; ./record.sh '' "$tmp/bad.csv" 2>/dev/null || code=$?
[ "$code" -eq 1 ] || fail "fila inválida debe salir con 1 (salió $code)"
[ ! -e "$tmp/bad.csv" ] || fail "fila inválida no debe escribir CSV"

echo ok
