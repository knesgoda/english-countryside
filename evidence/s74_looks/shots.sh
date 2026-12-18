#!/bin/bash
# Section 74: pictures of building looks in the real game, on an X server
# (xvfb), with real key presses (xdotool). Needs xvfb-run, xdotool and
# ImageMagick, `cargo build --release -p ec_game`, and the painted street
# from `cargo run --release -p ec_headless -- looks`
# (out/looks/looks_street.ecsave).
# Usage: evidence/s74_looks/shots.sh [out dir]   (run from the repository root)
set -u
OUT=${1:-/tmp/s74_shots}
mkdir -p "$OUT"
ROOT=$(pwd)

# shot NAME "keys" [env...]: starts the game on the painted street, presses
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

# Building ids on this street: 0 the county road's end, 1 the terrace
# pair, 2 a shop, 3 the cottage, 4 the semi, 5 a shop, 6 the same shop
# mirrored, 7 the pub.
# 1. The street from above: buff brick terrace with blue doors, the shop
#    and its mirrored twin (doors on the other side), the pub re-roofed.
shot street_above "W" EC_CAM=205,14,70 EC_YAW=15
# 2. At street level, the shop and its mirrored twin, then the pub.
shot street_level "W" EC_VIEW=street EC_CAM=188,-16,25
# 3. The mirrored shop's panel: its look, "Built mirrored", last change.
shot mirrored_panel "W" EC_CAM=190,12,40 EC_INSPECT_BUILDING=6
# 4. On the semi's panel: Insert (door), Home twice (a colour), End paints
#    it; the door drawn in its new colour.
shot paint_keys "Insert Home Home End W" EC_CAM=140,12,30 EC_INSPECT_BUILDING=4
# 5. The cottage is protected: End refuses and names Ctrl+End; Ctrl+End
#    paints it over the protection.
shot protected "Insert Home End W" EC_CAM=100,12,30 EC_INSPECT_BUILDING=3
shot protected_override "Insert Home End ctrl+End W" EC_CAM=100,12,30 EC_INSPECT_BUILDING=3
