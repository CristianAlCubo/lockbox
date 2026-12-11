#!/usr/bin/env bash
# Imprime las notas de una versión tomadas de CHANGELOG.md, con un enlace a sus cambios.
# Falla si la versión no tiene sección o está vacía. Uso: release-notes.sh X.Y.Z [CHANGELOG.md]
set -euo pipefail

version=${1:?uso: release-notes.sh X.Y.Z [CHANGELOG.md]}
file=${2:-CHANGELOG.md}

notes=$(awk -v v="$version" '
  /^\[[^]]+\]: / { if (found) exit }
  /^## \[/ {
    if (found) exit
    if (index($0, "## [" v "] ") == 1) { found = 1; next }
  }
  found { print }
' "$file" | sed -e :a -e '/^\n*$/{$d;N;ba' -e '}' | sed '/./,$!d')

if [ -z "$notes" ]; then
  echo "error: $file no tiene una sección «## [$version] - AAAA-MM-DD» con contenido" >&2
  exit 1
fi

link=$(awk -v v="$version" 'index($0, "[" v "]: ") == 1 { print substr($0, length(v) + 5) }' "$file")

printf '%s\n' "$notes"
if [ -n "$link" ]; then
  printf '\n**Ver cambios:** %s\n' "$link"
fi
