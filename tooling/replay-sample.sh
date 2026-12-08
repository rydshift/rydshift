#!/usr/bin/env bash
# Runs a crate's kept analysis under gdb and, at each number of seconds given, stops it and prints
# its memory and every thread's innermost and outermost frames: where a run that takes too long
# or grows too large is.
# Usage: pixi run replay:sample <kept run> <seconds>...
set -euo pipefail
if [ $# -lt 2 ]; then
  echo "usage: pixi run replay:sample <kept run> <seconds>..." >&2
  exit 2
fi
kept=$1
shift
driver="$PIXI_PROJECT_ROOT/target/debug/rydshift-driver"
commands=(-ex 'set pagination off' -ex 'set follow-fork-mode child' -ex run)
for _ in "$@"; do
  commands+=(-ex 'thread apply all bt 30' -ex 'thread apply all bt -30' -ex continue)
done
LD_LIBRARY_PATH="$(rustc --print sysroot)/lib" gdb -batch -nx "${commands[@]}" \
  --args "$driver" replay "$kept" &
debugger=$!
started=$SECONDS
for at in "$@"; do
  sleep "$((at - (SECONDS - started)))"
  # The replayed run is the newest process of the driver's name: the replay that started it is older.
  if ! run=$(pgrep -n -x rydshift-driver); then
    echo "the run ended before $at seconds" >&2
    break
  fi
  echo "=== stopping the run, process $run, at $at seconds; its memory: $(ps -o rss= -p "$run") KB"
  kill -INT "$run"
done
wait "$debugger"
