#!/bin/sh
cd "$(dirname "$0")" || exit 1
xattr -d com.apple.quarantine komersant 2>/dev/null
printf '\033[8;25;80t'
i=0
while [ "$i" -lt 20 ]; do
  size=$(stty size 2>/dev/null) || size="0 0"
  rows=${size% *}
  cols=${size#* }
  [ "$rows" -ge 25 ] 2>/dev/null && [ "$cols" -ge 80 ] 2>/dev/null && break
  sleep 0.1
  i=$((i + 1))
done
./komersant
s=$?
if [ "$s" != 0 ]; then
  printf '\nГра завершилася з помилкою (%s). Якщо вікно замале, розтягніть його щонайменше до 80 × 25 і запустіть гру знову.\n' "$s"
  printf 'Натисніть Enter, щоб закрити вікно.\n'
  read -r _
fi
exit "$s"
