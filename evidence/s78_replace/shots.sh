#!/bin/bash
# Section 78: pictures of rebuilding like for like in the real game, on an X server
# (xvfb), with real key presses (xdotool). Needs xvfb-run, xdotool and
# ImageMagick, `cargo build --release -p ec_game`, and the lane
# from `cargo run --release -p ec_headless -- replace`
# (out/replace/replace_lane.ecsave).
# Usage: evidence/s78_replace/shots.sh [out dir]   (run from the repository root)
set -u
OUT=${1:-/tmp/s78_shots}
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
env $* EC_SETTINGS=$OUT/prefs EC_LOAD=out/replace/replace_lane.ecsave EC_DAYLIGHT=1 EC_PAUSED=1 ./target/release/ec_game --blank > "$OUT/$name.log" 2>&1 &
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

# The lane: Cottages 1 to 4 rebuilt in stone (9 m wide), Cottage 5
# protected and left, Cottage 6 beyond the box.
shot lane_above "W" EC_CAM=168,10,70 EC_YAW=0
# Cottage 6's panel, Ctrl+Insert pressed: what it could be rebuilt as.
shot offer "ctrl+Insert W" EC_CAM=205,10,40 EC_INSPECT_BUILDING=6
# Ctrl+Insert three times reaches the third offer, Stone cottage; then
# Alt+Insert rebuilds every cottage within 100 m in stone (Cottage 5 is
# protected and left, saying why).
shot rebuilt "ctrl+Insert ctrl+Insert ctrl+Insert alt+Insert W" EC_CAM=168,10,70 EC_INSPECT_BUILDING=6
