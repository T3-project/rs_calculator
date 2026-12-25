#!/usr/bin/env bash
set -euo pipefail
unset WAYLAND_DISPLAY
target/release/rs-calculator &
pid=$!
trap 'kill "$pid" 2>/dev/null || true' EXIT
win=$(timeout 15 xdotool search --sync --name Calculator | head -1)
xdotool windowfocus "$win"
xdotool key 3 0 asterisk 5 Return
for mode in 1 2 3 4 5 0; do
  eval "$(xdotool getwindowgeometry --shell "$win")"
  xdotool mousemove --window "$win" "$((WIDTH / 2))" 24 click 1
  sleep 0.2
  xdotool mousemove --window "$win" "$((WIDTH / 2))" "$((79 + 40 * mode))" click 1
  sleep 0.3
  eval "$(xdotool getwindowgeometry --shell "$win")"
  if ((mode > 0 && mode < 5)); then
    ((WIDTH >= 680))
  else
    ((WIDTH < 500))
  fi
done
kill -0 "$pid"
