#!/usr/bin/env bash
# Run under Xvfb on Ubuntu with xdotool, bash, vim, Python 3 and GDK 3.
set -euo pipefail
app=$(realpath "$1")
out=$(mktemp -d)
echo "Results in $out"
export XDG_CONFIG_HOME="$out/config" LIBGL_ALWAYS_SOFTWARE=1 GDK_BACKEND=x11
unset WAYLAND_DISPLAY
mkdir -p "$XDG_CONFIG_HOME/TermWiz"
cd "$out"
cat > "$XDG_CONFIG_HOME/TermWiz/settings.json" <<'JSON'
{"size":14,"dim":0.16,"confirm":false,"default":"Bash","pid":false,"custom":[{"name":"Bash","exe":"/bin/bash","args":["--noprofile","--norc","-i"],"vars":[["HISTFILE","/dev/null"],["PS1","\\[\\e[38;5;85m\\]dev\\[\\e[0m\\]  \\[\\e[38;5;110m\\]~/orbit\\[\\e[0m\\]  $ "]]}]}
JSON
python3 - <<'PY'
import os,json
p="config/TermWiz/settings.json"
s=json.load(open(p))
s["custom"][0]["cwd"]=os.getcwd()
json.dump(s,open(p,"w"))
PY
cat > orbit.rs <<'RUST'
use std::f64::consts::TAU;

fn orbit(r: f64, step: usize) -> (f64, f64) {
    let angle = TAU * step as f64 / 12.0;
    (r * angle.cos(), r * angle.sin())
}

fn main() {
    println!("  ORBIT    x         y");
    for i in 0..12 {
        let (x, y) = orbit(24.0, i);
        println!("  {i:02}   {x:7.2}   {y:7.2}");
    }
}
RUST
"$app" >app.log 2>&1 &
pid=$!
trap 'kill "$pid" 2>/dev/null || true' EXIT
for n in {1..100}; do
 w=$(xdotool search --onlyvisible --pid "$pid" --name TermWiz 2>/dev/null | head -1 || true)
 if test -n "$w"; then break; fi
 sleep .25
done
if test -z "$w";then cat app.log;exit 1;fi
xdotool windowfocus "$w"
sleep 1
key(){ xdotool key --clearmodifiers "$1"; sleep .5; }
type(){ xdotool type --delay 25 -- "$1"; }
command_line(){ type "$1"; key Return; }
snap(){
sleep 1
python3 - "$1" "$w" <<'PY'
import ctypes as c,sys
g=c.CDLL('libgdk-3.so.0')
p=c.c_void_p
g.gdk_init(None,None)
g.gdk_get_default_root_window.restype=p
w=p(g.gdk_get_default_root_window()); assert w
g.gdk_pixbuf_get_from_window.restype=p
buf=p(g.gdk_pixbuf_get_from_window(w,130,100,1100,700))
assert buf
assert g.gdk_pixbuf_save(buf,sys.argv[1].encode(),b'png',None,None)
PY
}

command_line 'echo $((6*7)) > live.ok'
grep -qx 42 live.ok
key ctrl+shift+e
sleep 1
command_line 'stty size > split.ok'
read -r rows cols < split.ok
test "$rows" -gt 10 && test "$cols" -lt 80
command_line 'clear'
command_line 'rustc --edition 2024 orbit.rs && ./orbit'
for n in {1..60};do test -x orbit && break; sleep .5;done
test -x orbit
key ctrl+shift+j
command_line 'vim -Nu NONE -i NONE -n orbit.rs'
sleep 1
command_line ':syntax on'
command_line ':set number laststatus=2'
key ctrl+l
snap workspace.png
command_line ':q!'
command_line 'echo VimExited > vim.ok'
grep -qx VimExited vim.ok
key ctrl+shift+p
snap commands.png
key Escape
key ctrl+comma
snap profiles.png
xdotool mousemove --window "$w" 170 209 click 1
snap colors.png
xdotool mousemove --window "$w" 450 314 click 1
sleep .5
xdotool mousemove --window "$w" 170 290 click 1
snap frame.png
sleep 1
key Escape
key ctrl+shift+t
sleep .8
command_line 'echo fresh > new.ok'
grep -qx fresh new.ok
key ctrl+shift+w
key ctrl+shift+f
type VimExited
key Return
snap search.png
key Escape
key ctrl+shift+w
if test "${TERMWIZ_EXTENDED:-0}" = 1; then
command_line 'seq 1 40000; echo ready > bulk.ok'
for i in {1..120}; do test -f bulk.ok && break; sleep .25; done
grep ready bulk.ok
sleep 1
snap bulk.png
key ctrl+shift+i
command_line 'echo fail > should-not-exist'
test ! -f should-not-exist
key ctrl+shift+i
command_line 'echo unlocked > lock.ok'
grep unlocked lock.ok
key ctrl+shift+e
key ctrl+shift+o
key ctrl+shift+e
sleep 1
for n in 1 2 3 4; do
 command_line "echo \$\$ > pane$n.ok"
 key ctrl+shift+j
done
test "$(cat pane*.ok|sort -u|wc -l)" = 4
key ctrl+shift+z
command_line 'stty size > zoom.ok'
key ctrl+shift+z
command_line 'stty size > small.ok'
test "$(cat zoom.ok)" != "$(cat small.ok)"
snap grid.png
key ctrl+shift+p
type 'save workspace'
key Return
sleep .5
type 'Develop'
key Return
sleep 1
snap saved.png
cat config/TermWiz/settings.json | tail -25
python3 -c 'import json; d=json.load(open("config/TermWiz/settings.json")); assert d["layouts"][0][0]=="Develop" and len(d["layouts"][0][1][0]["profiles"])==4'
key ctrl+shift+p
type 'open workspace'
key Return
sleep 1
snap restored.png
command_line 'echo $ > restored.ok'
test -s restored.ok
if grep -qx "$(cat restored.ok)" pane*.ok; then exit 1; fi
echo "Extended smoke passed"

for n in {1..4}; do key ctrl+shift+w; done
for n in {1..3}; do key ctrl+shift+w; done
fi
key ctrl+shift+w
for n in {1..30}; do kill -0 "$pid" 2>/dev/null || break; sleep .25; done
if kill -0 "$pid" 2>/dev/null; then cat app.log;exit 1;fi
wait "$pid"
trap - EXIT
python3 -c 'import json; assert json.load(open("config/TermWiz/settings.json"))["colors"][0] == [16,19,36]'
echo "Linux GUI smoke passed"
