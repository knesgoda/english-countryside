#!/bin/bash
# Section 77: pictures of standing water in the real game, on an X server
# (xvfb), with real key presses (xdotool). Needs xvfb-run, xdotool and
# ImageMagick, `cargo build --release -p ec_game`, and the pit street and the brook over its valley
# from `cargo run --release -p ec_headless -- ponds`
# (out/ponds/ponds_pit.ecsave and ponds_brim.ecsave).
# Usage: evidence/s77_ponds/shots.sh [out dir]   (run from the repository root)
set -u
OUT=${1:-/tmp/s77_shots}
mkdir -p "$OUT"
ROOT=$(pwd)

# shot NAME "keys" [env...]: starts the game on the pit street and the brook over its valley, presses
# the keys (W waits 1 s, ctrl+x / shift+x hold the modifier), then takes
# NAME.png.
shot() {
  local name=$1 keys=$2; shift 2
  cat > "$OUT/inner.sh" <<INNER
#!/bin/bash
cd "$ROOT"
env $* EC_SETTINGS=$OUT/prefs EC_LOAD=out/ponds/$SAVE EC_DAYLIGHT=1 EC_PAUSED=1 ./target/release/ec_game --blank > "$OUT/$name.log" 2>&1 &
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

# The pit dug 4 m deep after a day of heavy rain: Pit Lane and the cottage
# under water.
SAVE=ponds_pit.ecsave shot pit_above "W" EC_CAM=400,300,110 EC_YAW=20
SAVE=ponds_pit.ecsave shot pit_cottage "W" EC_CAM=400,300,45 EC_INSPECT_BUILDING=1
# Mill Brook 0.3 m over the top of its valley, spreading onto the land
# beyond.
SAVE=ponds_brim.ecsave shot brim "W" EC_CAM=-185,0,420 EC_YAW=90
