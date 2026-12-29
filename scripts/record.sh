#!/bin/sh
# Agrega la fila de `xr --oneline` al CSV y avisa si la venta rompe el mínimo de 20 días. Ver README.md.
# Uso: ./record.sh "$(xr --oneline)" [csv]
set -eu
export LC_ALL=C # punto decimal en awk sin importar el locale

row=${1-}
csv=${2:-$(dirname "$0")/../history.csv}
days=20 # ventana de la alerta, en filas del CSV (~días hábiles)

printf '%s\n' "$row" | grep -Eq '^[0-9]{2}/[0-9]{2}/[0-9]{4},[0-9]+\.[0-9]+,[0-9]+\.[0-9]+$' ||
  { echo "record: fila inválida: $row" >&2; exit 1; }
date=${row%%,*}
sell=${row##*,}

[ -f "$csv" ] || echo 'sunat_date,buy,sell' > "$csv"
# alerta: sell actual < mínimo de las últimas $days filas de otras fechas (estricto: los repetidos no alertan)
awk -F, -v d="$date" -v s="$sell" -v w="$days" 'NR > 1 && $1 != d { v[++n] = $3 + 0 }
  END { if (n < w) exit; m = v[n]; for (i = n - w + 1; i < n; i++) if (v[i] < m) m = v[i]
        if (s + 0 < m) printf "ALERTA: venta %.3f < mín %d días %.3f\n", s, w, m }' "$csv"
grep -q "^$date," "$csv" || echo "$row" >> "$csv"
