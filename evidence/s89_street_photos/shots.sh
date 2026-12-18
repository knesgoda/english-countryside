#!/bin/bash
# Section 89: street-level panoramas in the real game, on an X server
# (xvfb), with real key presses (xdotool). Needs xvfb-run, xdotool and
# ImageMagick, `cargo build --release -p ec_game`, and the lane
# from `cargo run --release -p ec_headless -- looks`
# (out/looks/looks_street.ecsave).
# Usage: evidence/s89_street_photos/shots.sh [out dir]   (run from the repository root)
set -u
OUT=${1:-/tmp/s89_shots}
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
    Q) xdotool keydown q; sleep 4; xdotool keyup q ;;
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

# Both runs keep their photos in $OUT/game/photos (EC_OUT).
# 1. Standing in the lane (EC_VIEW=street): Alt+P takes a panorama (four
#    quarter turns joined), then the game's own picture is copied out.
shot street_taking "W W alt+p W W W W W W W W" EC_OUT=$OUT/game EC_VIEW=street EC_CAM=150,14,55 EC_YAW=180
# 2. Later, from above: the semi (building 4) demolished, then
#    Alt+Shift+P puts the walker back where the panorama was taken and
#    shows it along the bottom.
shot street_compare "W ctrl+BackSpace W alt+shift+p W W W" EC_OUT=$OUT/game EC_CAM=150,30,120 EC_YAW=0 EC_INSPECT_BUILDING=4
cp "$OUT"/game/photos/pano_0000_*.png "$OUT/game_pano_before.png"
# 3. Review: Q held (turning) while the panorama is taken; the eye holds
#    still, so it matches the first.
shot street_turning "W W alt+p Q W W W W W W" EC_OUT=$OUT/held EC_VIEW=street EC_CAM=150,14,55 EC_YAW=180
cp "$OUT"/held/photos/pano_0000_*.png "$OUT/held_pano.png"
compare -metric RMSE "$OUT/game_pano_before.png" "$OUT/held_pano.png" null: 2>&1; echo " (RMSE, Q held vs not)"
cat "$OUT/game/photos/photos.ecphotos"
