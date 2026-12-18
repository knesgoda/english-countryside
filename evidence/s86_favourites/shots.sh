#!/bin/bash
# Section 86: pictures of favourites in the real game, on an X server
# (xvfb), with real key presses (xdotool). Needs xvfb-run, xdotool and
# ImageMagick, `cargo build --release -p ec_game`, and the lane
# from `cargo run --release -p ec_headless -- hogs`
# (out/hogs/hog_street.ecsave).
# Usage: evidence/s86_favourites/shots.sh [out dir]   (run from the repository root)
set -u
OUT=${1:-/tmp/s86_shots}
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
env $* EC_SETTINGS=$OUT/prefs EC_LOAD=out/hogs/hog_street.ecsave EC_DAYLIGHT=1 EC_PAUSED=1 ./target/release/ec_game --blank > "$OUT/$name.log" 2>&1 &
pid=\$!
sleep 12
wid=\$(xdotool search --name 'English Countryside' | tail -1)
xdotool windowfocus --sync \$wid
xdotool mousemove 1600 150
for k in $keys; do
  case \$k in
    W) sleep 1 ;;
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

# A favourites file from an earlier session, one entry from a pack that
# is not installed.
cat > "$OUT/favourites.ecfav" <<FAV
ec-favourites 1
group Garden bits
prop bench
paint gravel
building pack.tea_room
building ec.cottage
FAV
# Take up the group's favourites one by one: bench, gravel, then (the
# tea room passed over) the cottage.
shot fav_first "W alt+shift+f" EC_CAM=240,0,60 EC_YAW=200
shot fav_cottage "W alt+shift+f alt+shift+f alt+shift+f" EC_CAM=240,0,60 EC_YAW=200
