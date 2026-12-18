#!/bin/bash
# Section 87: pictures of the eyedropper in the real game, on an X server
# (xvfb), with real key presses (xdotool). Needs xvfb-run, xdotool and
# ImageMagick, `cargo build --release -p ec_game`, and the lane
# from `cargo run --release -p ec_headless -- looks`
# (out/looks/looks_street.ecsave).
# Usage: evidence/s87_eyedropper/shots.sh [out dir]   (run from the repository root)
set -u
OUT=${1:-/tmp/s87_shots}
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

# The looks street (Section 74): building 6 is the mirrored shop with a
# red door and black windows. Alt+I takes up another like it; the mouse is
# then moved onto open ground east of the pub, where the ghost shows.
shot eyedrop_shop "W alt+i M W" EC_CAM=215,0,45 EC_YAW=180 EC_INSPECT_BUILDING=6
