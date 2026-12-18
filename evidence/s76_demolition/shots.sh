#!/bin/bash
# Section 76: pictures of demolition in the real game, on an X server
# (xvfb), with real key presses (xdotool). Needs xvfb-run, xdotool and
# ImageMagick, `cargo build --release -p ec_game`, and the cleared street
# from `cargo run --release -p ec_headless -- demolition`
# (out/demolition/demolition_street.ecsave).
# Usage: evidence/s76_demolition/shots.sh [out dir]   (run from the repository root)
set -u
OUT=${1:-/tmp/s76_shots}
mkdir -p "$OUT"
ROOT=$(pwd)

# shot NAME "keys" [env...]: starts the game on the cleared street, presses
# the keys (W waits 1 s, ctrl+x / shift+x hold the modifier), then takes
# NAME.png.
shot() {
  local name=$1 keys=$2; shift 2
  cat > "$OUT/inner.sh" <<INNER
#!/bin/bash
cd "$ROOT"
env $* EC_SETTINGS=$OUT/prefs EC_LOAD=out/demolition/demolition_street.ecsave EC_DAYLIGHT=1 EC_PAUSED=1 ./target/release/ec_game --blank > "$OUT/$name.log" 2>&1 &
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

# Market Street in Creative: the four empty terrace houses at its west end
# (16 to 22) cleared; 2 to 14 lived in, 24 empty.
# 1. The terrace from above, its west end cleared.
shot street_cleared "W" EC_CAM=235,15,55 EC_YAW=10
# 2. A lived-in house's panel: Ctrl+Backspace is refused with the reason.
shot refused "ctrl+BackSpace W" EC_CAM=235,15,40 EC_INSPECT_BUILDING=1
# 3. The bulldozer pressed twice: clearing an area of buildings.
shot clear_tool "BackSpace BackSpace W" EC_CAM=235,15,40
