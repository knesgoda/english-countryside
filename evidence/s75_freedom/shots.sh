#!/bin/bash
# Section 75: pictures of freedom mode in the real game, on an X server
# (xvfb), with real key presses (xdotool). Needs xvfb-run, xdotool and
# ImageMagick, `cargo build --release -p ec_game`, and the freedom street
# from `cargo run --release -p ec_headless -- freedom`
# (out/freedom/freedom_street.ecsave).
# Usage: evidence/s75_freedom/shots.sh [out dir]   (run from the repository root)
set -u
OUT=${1:-/tmp/s75_shots}
mkdir -p "$OUT"
ROOT=$(pwd)

# shot NAME "keys" [env...]: starts the game on the freedom street, presses
# the keys (W waits 1 s, ctrl+x / shift+x hold the modifier), then takes
# NAME.png.
shot() {
  local name=$1 keys=$2; shift 2
  cat > "$OUT/inner.sh" <<INNER
#!/bin/bash
cd "$ROOT"
env $* EC_SETTINGS=$OUT/prefs EC_LOAD=out/freedom/freedom_street.ecsave EC_DAYLIGHT=1 EC_PAUSED=1 ./target/release/ec_game --blank > "$OUT/$name.log" 2>&1 &
pid=\$!
sleep 12
wid=\$(xdotool search --name 'English Countryside' | tail -1)
xdotool windowfocus --sync \$wid
xdotool mousemove 1600 150
for k in $keys; do
  case \$k in
    W) sleep 1 ;;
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

# Building ids on this street: 0 the county road's end, 1 Cottage 1,
# 2 Cottage 2 tucked 0.5 m into it (freedom mode), 3 Cottage 3 turned 15
# degrees with its corner 0.6 m in (freedom mode), 4 Cottage 4 built wall
# to wall as usual.
# 1. The row from above.
shot street_above "W" EC_CAM=55,24,45 EC_YAW=10
# 2. The tucked cottage's panel: "Walls run 0.5 m into Cottage 1 (freedom
#    mode)".
shot tucked_panel "W" EC_CAM=55,24,35 EC_INSPECT_BUILDING=2
# 3. The building tool with freedom mode turned on (Shift+Backslash): the
#    tool line and the message.
shot freedom_on "b shift+backslash W" EC_CAM=55,24,35
