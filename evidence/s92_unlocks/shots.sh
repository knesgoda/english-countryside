#!/bin/bash
# Section 92: custom unlock settings in the real game, on an X server
# (xvfb), with real key presses (xdotool). Needs xvfb-run, xdotool and
# ImageMagick, `cargo build --release -p ec_game`, and the lane
# from `cargo run --release -p ec_headless -- looks`
# (out/looks/looks_street.ecsave), and the Section 42 region from
# `cargo run --release -p ec_headless -- watch` (out/watch_mid.ecsave).
# Usage: evidence/s92_unlocks/shots.sh [out dir]   (run from the repository root)
set -u
OUT=${1:-/tmp/s92_shots}
mkdir -p "$OUT"
ROOT=$(pwd)

# shot NAME "keys" [env...]: starts the game on the lane, presses
# the keys (W waits 1 s, ctrl+x / shift+x hold the modifier), then takes
# NAME.png.
shot() {
  local name=$1 keys=$2; shift 2
  cat > "$OUT/inner.sh" <<INNER
#!/bin/bash
cd "$ROOT"
env EC_SETTINGS=$OUT/prefs EC_LOAD=out/looks/looks_street.ecsave EC_DAYLIGHT=1 EC_PAUSED=1 $* ./target/release/ec_game --blank > "$OUT/$name.log" 2>&1 &
pid=\$!
sleep 12
wid=\$(xdotool search --name 'English Countryside' | tail -1)
xdotool windowfocus --sync \$wid
xdotool mousemove 1600 150
for k in $keys; do
  case \$k in
    W) sleep 1 ;;
    M) xdotool mousemove 1050 600; sleep 1 ;;
    H?) xdotool keydown \${k#H}; sleep 2; xdotool keyup \${k#H} ;;
    *+*+*+*) a=\${k%%+*}; r=\${k#*+}; b=\${r%%+*}; r=\${r#*+}; c=\${r%%+*}; d=\${r#*+}; xdotool keydown \$a; xdotool keydown \$b; xdotool keydown \$c; sleep 0.2; xdotool key \$d; sleep 0.2; xdotool keyup \$c; xdotool keyup \$b; xdotool keyup \$a; sleep 0.4 ;;
    *+*+*) a=\${k%%+*}; r=\${k#*+}; b=\${r%%+*}; c=\${r#*+}; xdotool keydown \$a; xdotool keydown \$b; sleep 0.2; xdotool key \$c; sleep 0.2; xdotool keyup \$b; xdotool keyup \$a; sleep 0.4 ;;
    *+*) xdotool keydown \${k%%+*}; sleep 0.2; xdotool key \${k#*+}; sleep 0.2; xdotool keyup \${k%%+*}; sleep 0.4 ;;
    *) xdotool key \$k; sleep 0.4 ;;
  esac
done
sleep 2
import -window root -crop 1600x900+0+0 "$OUT/$name.png"
kill \$pid
wait \$pid 2>/dev/null
INNER
  chmod +x "$OUT/inner.sh"
  xvfb-run -a -s "-screen 0 1920x1080x24" "$OUT/inner.sh"
}

# The region of Section 42 (out/watch_mid.ecsave, 196 residents).
# 1. Alt+F1: as the village grows; the panel says which step it has
#    reached and what the next opens.
shot unlocks_progression "W alt+F1 W" EC_OUT=$OUT/game EC_LOAD=out/watch_mid.ecsave
# 2. The same, then the building tool on the station (EC_TOOL_DEF), the
#    pointer on open ground: the ghost is refused until 400 residents.
shot unlocks_station "W alt+F1 W M W" EC_OUT=$OUT/game2 EC_LOAD=out/watch_mid.ecsave EC_TOOL_DEF=ec.station
