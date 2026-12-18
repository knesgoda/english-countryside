#!/bin/bash
# Section 84: pictures of building works in the real game, on an X server
# (xvfb), with real key presses (xdotool). Needs xvfb-run, xdotool and
# ImageMagick, `cargo build --release -p ec_game`, and the lane
# from `cargo run --release -p ec_headless -- site`
# (out/site/site_street.ecsave).
# Usage: evidence/s84_site/shots.sh [out dir]   (run from the repository root)
set -u
OUT=${1:-/tmp/s84_shots}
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
env $* EC_SETTINGS=$OUT/prefs EC_LOAD=out/site/site_street.ecsave EC_DAYLIGHT=1 EC_PAUSED=1 ./target/release/ec_game --blank > "$OUT/$name.log" 2>&1 &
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

# Two sites on Market Street at 10:00 on day 5: a rear extension going
# up in scaffolding with a skip, pallet, mixer, van and builders; next
# door but one, a new door and stair waiting for the same builders.
shot site_above "W" EC_NO_PANELS=1 EC_CAM=255,14,45 EC_YAW=200
# Closer, the extension from behind.
shot site_close "W" EC_NO_PANELS=1 EC_CAM=257,18,22 EC_YAW=215
# The house's panel: the stage, the builders, the kit and Shift+8.
shot site_panel "W" EC_CAM=257,16,40 EC_YAW=200 EC_INSPECT_BUILDING=2
