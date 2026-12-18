#!/bin/bash
# Section 79: pictures of a designed street in the real game, on an X server
# (xvfb), with real key presses (xdotool). Needs xvfb-run, xdotool and
# ImageMagick, `cargo build --release -p ec_game`, and the lane
# from `cargo run --release -p ec_headless -- roads`
# (out/roads/roads_street.ecsave).
# Usage: evidence/s79_roads/shots.sh [out dir]   (run from the repository root)
set -u
OUT=${1:-/tmp/s79_shots}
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
env $* EC_SETTINGS=$OUT/prefs EC_LOAD=out/roads/roads_street.ecsave EC_DAYLIGHT=1 EC_PAUSED=1 ./target/release/ec_game --blank > "$OUT/$name.log" 2>&1 &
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

# The lane designed: setts, a cycle lane each way, parking bays and a
# 3 m verge with trees every 10 m on the side away from the cottages.
shot street_above "W" EC_CAM=200,-5,60 EC_YAW=0
# Close, at an angle.
shot street_close "W" EC_CAM=175,-6,30 EC_YAW=35
# The lane's panel: Tab to the right verge, PageUp: 1 m fits; 1.5 m
# would run into the cottages and is refused, saying so.
shot refused "Tab Tab Tab Tab Tab Prior Prior Prior Prior W" EC_CAM=200,-5,60 EC_INSPECT_WAY=17
