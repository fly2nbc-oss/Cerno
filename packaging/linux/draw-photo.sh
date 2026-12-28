#!/bin/sh
# Opens a photo until Cerno logs that it drew it, at most 30 s: draw-photo.sh <log> <command...>
#
# For CI's install tests, under xvfb-run and in any distribution's sh. Cerno runs until it is
# stopped; `timeout` passes the signal on to it and what it started, as when the 30 s are over.
# The log is judged by the caller, so this always succeeds.
log=$1
shift
: >"$log"
timeout 30 "$@" >"$log" 2>&1 &
cerno=$!
while kill -0 "$cerno" 2>/dev/null; do
    if grep -q "start-up: first photo drawn" "$log"; then
        sleep 1 # what it logs right after the first photo
        kill "$cerno" 2>/dev/null
        break
    fi
    sleep 0.2
done
wait "$cerno"
exit 0
