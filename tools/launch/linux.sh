#!/bin/sh
cd "$(dirname "$0")" || exit 1
if [ ! -t 1 ]; then
  for t in gnome-terminal x-terminal-emulator konsole xfce4-terminal xterm; do
    command -v "$t" >/dev/null || continue
    case $t in
      gnome-terminal) exec gnome-terminal --geometry=80x25 -- ./komersant.sh ;;
      xterm) exec xterm -geometry 80x25 -e ./komersant.sh ;;
      *) exec "$t" -e ./komersant.sh ;;
    esac
  done
  echo "komersant: no terminal program found; open a terminal and run ./komersant" >&2
  exit 1
fi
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
  printf 'Натисніть Enter, щоб вийти.\n'
  read -r _
fi
exit "$s"
