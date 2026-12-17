#!/bin/bash
# Section 71 (T-18 at G5): the accessibility QA run in the real game, with
# real key presses (xdotool) on an X server (xvfb), as used for this folder's
# pictures. Needs xvfb-run, xdotool and ImageMagick, and
# `cargo build --release -p ec_game` first; the collision saves come from
# `cargo run --release -p ec_headless -- t31g4` (out/t31g4_*.ecsave).
# Usage: evidence/t18_g5/qa.sh [out dir]   (run from the repository root)
set -u
OUT=${1:-/tmp/t18_qa}
mkdir -p "$OUT"
ROOT=$(pwd)

# shot NAME "game args" "keys" [env...]: starts the game, presses the keys
# (W waits 1 s, H 0.3 s, S:name takes a picture, ctrl+x holds Ctrl for x),
# then takes NAME.png.
shot() {
  local name=$1 args=$2 keys=$3; shift 3
  cat > "$OUT/inner.sh" <<INNER
#!/bin/bash
cd "$ROOT"
env $* ./target/release/ec_game $args > "$OUT/$name.log" 2>&1 &
pid=\$!
sleep 12
wid=\$(xdotool search --name 'English Countryside' | tail -1)
xdotool windowfocus --sync \$wid
xdotool mousemove 800 450
for k in $keys; do
  case \$k in
    W) sleep 1 ;;
    H) sleep 0.3 ;;
    S:*) import -window root "$OUT/\${k#S:}.png" ;;
    *+*) xdotool keydown \${k%%+*}; sleep 0.2; xdotool key \${k#*+}; sleep 0.2; xdotool keyup \${k%%+*}; sleep 0.4 ;;
    *) xdotool key \$k; sleep 0.4 ;;
  esac
done
sleep 1
import -window root "$OUT/$name.png"
kill \$pid
wait \$pid 2>/dev/null
INNER
  chmod +x "$OUT/inner.sh"
  xvfb-run -a -s "-screen 0 1920x1080x24" "$OUT/inner.sh"
}

L=out/t31g4_minor_down.ecsave
P=$OUT/prefs
rm -f "$P".*
# 1. The settings panel by keyboard: B's job moved onto T.
shot panel "--blank" "ctrl+comma W Down Down Down Down Down Down Return b t" EC_SETTINGS=$P.keys
echo "== settings file after the panel"; cat "$P.keys"
# 2. A new game with the same settings file: T is the building tool.
shot kept "--blank" "t" EC_SETTINGS=$P.keys
# 3, 4. Captions at a collision; high contrast with the largest text.
shot caption "--blank" "" EC_SETTINGS=$P.c EC_LOAD=$L EC_SPEED=0 EC_DAYLIGHT=1 EC_CAM=-240,2.6,60
shot contrast "--blank" "" EC_SETTINGS=$P.hc EC_LOAD=$L EC_SPEED=0 EC_DAYLIGHT=1 EC_CAM=-240,2.6,60 EC_CONTRAST=1 EC_TEXT=2
# 5. The ambulance's siren, a picture every few seconds.
shot siren "--blank" "W W W W W W S:siren_a W W W W W W S:siren_b W W W W W W S:siren_c W W W W W W S:siren_d" EC_SETTINGS=$P.s EC_LOAD=$L EC_SPEED=1 EC_DAYLIGHT=1 EC_CAM=-240,2.6,200
# 6, 7. Lights applied (Enter) with their shapes; Stop signs in high contrast.
shot lights "--blank" "Return W Z Z Return W W W" EC_SETTINGS=$P.l EC_AUTOPLAY=1 EC_JUNCTION_DRAFT=lights EC_CAM=200,0,45 EC_DAYLIGHT=1
shot signs "--blank" "Return W" EC_SETTINGS=$P.g EC_AUTOPLAY=1 EC_JUNCTION_DRAFT=stop EC_CAM=200,0,30 EC_DAYLIGHT=1 EC_CONTRAST=1 EC_PAUSED=1
# 8. Heavy rain, two pictures 1 s apart, without and with reduced motion.
shot rain_moving "--families" "S:rain_moving_a W S:rain_moving_b" EC_SETTINGS=$P.r1 EC_RAIN=heavy EC_NO_PANELS=1 EC_SPEED=0 EC_CAM=0,-170,60
shot rain_still "--families" "S:rain_still_a W S:rain_still_b" EC_SETTINGS=$P.r2 EC_RAIN=heavy EC_NO_PANELS=1 EC_SPEED=0 EC_CAM=0,-170,60 EC_MOTION=1
# 9. An ambulance's light at a scene, six pictures, flashing and steady.
L2=out/t31g4_minor_crew.ecsave
shot flash "--blank" "S:flash1 H S:flash2 H S:flash3 H S:flash4 H S:flash5 H S:flash6" EC_SETTINGS=$P.f1 EC_LOAD=$L2 EC_PAUSED=1 EC_DAYLIGHT=1 EC_CAM=-240,2.6,30 EC_NO_PANELS=1
shot steady "--blank" "S:steady1 H S:steady2 H S:steady3 H S:steady4 H S:steady5 H S:steady6" EC_SETTINGS=$P.f2 EC_LOAD=$L2 EC_PAUSED=1 EC_DAYLIGHT=1 EC_CAM=-240,2.6,30 EC_NO_PANELS=1 EC_STEADY=1

cd "$OUT"
crop() { convert "$1" -crop 1600x900+0+0 +repage "$2"; }
for m in moving still; do
  crop rain_${m}_a.png a.png; crop rain_${m}_b.png b.png
  echo "rain, $m: $(compare -metric AE -fuzz 2% a.png b.png null: 2>&1) of 1440000 pixels changed in 1 s"
done
for m in flash steady; do
  echo -n "blue light, $m: pixels differing from the first picture:"
  for i in 2 3 4 5 6; do echo -n " $(compare -metric AE -fuzz 2% ${m}1.png ${m}$i.png null: 2>&1)"; done; echo
done
