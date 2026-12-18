#!/bin/bash
# Section 90: cinematic camera routes in the real game, on an X server
# (xvfb), with real key presses (xdotool). Needs xvfb-run, xdotool and
# ImageMagick, `cargo build --release -p ec_game`, and the lane
# from `cargo run --release -p ec_headless -- looks`
# (out/looks/looks_street.ecsave).
# Usage: evidence/s90_routes/shots.sh [out dir]   (run from the repository root)
set -u
OUT=${1:-/tmp/s90_shots}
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
env $* EC_SETTINGS=$OUT/prefs EC_LOAD=out/looks/looks_street.ecsave EC_DAYLIGHT=1 EC_PAUSED=1 ./target/release/ec_game --blank > "$OUT/$name.log" 2>&1 &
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

# All runs keep their routes in $OUT/game/routes.ecroutes (EC_OUT).
# 1. Making a route from above: Alt+V, turn (Q held), Alt+V, zoom in
#    (= held), Alt+V, then Ctrl+Alt+V keeps it.
shot route_kept "W alt+v Hq alt+v Hequal alt+v ctrl+alt+v W" EC_OUT=$OUT/game EC_CAM=150,14,120 EC_YAW=180
cat "$OUT/game/routes.ecroutes"
# 2. A new game: Ctrl+Alt+Shift+V plays the kept route (panels and clock
#    hidden while it plays); the picture is taken part way through.
shot route_playing "W ctrl+alt+shift+v W" EC_OUT=$OUT/game EC_CAM=150,14,300 EC_YAW=0
# 3. The same, waited out: the route ends and the panels come back.
shot route_ended "W ctrl+alt+shift+v W W W W W W W W W W" EC_OUT=$OUT/game EC_CAM=150,14,300 EC_YAW=0
