#!/bin/sh
SD="${SLOT_ROOT:-/mnt/sdcard}"
SYS="$SD/System"
RUN="${AGS_RUN:-/run}"
LOGS="$SD/Logs"
SESSION_MAX=65536
export SLOT_ROOT="$SD"
export SLOT_RUN="$RUN"

mkdir -p "$LOGS" 2>/dev/null
for f in slot.log slot.log.1 slot-session.log slot-session.log.1 slot-card.log ags-shutdown-trace.log input-trace.log slot-library.log slot-startup-r2.log slot-original.log; do
	[ -f "$SD/$f" ] && mv -f "$SD/$f" "$LOGS/$f"
done
[ -d "$SD/crash" ] && [ ! -e "$LOGS/crash" ] && mv "$SD/crash" "$LOGS/crash"

[ $(wc -c < "$LOGS/slot-session.log" 2>/dev/null || echo 0) -gt "$SESSION_MAX" ] \
	&& mv -f "$LOGS/slot-session.log" "$LOGS/slot-session.log.1"

log() {
	echo "$(date '+%F %T') $*" >> "$LOGS/slot-session.log" 2>/dev/null
}

pid="$(cat "$RUN/slot-led.pid" 2>/dev/null)"
if [ -z "$pid" ] || [ ! -d "/proc/$pid" ]; then
	sh "$SYS/led.sh" once
	sh "$SYS/led.sh" loop > /dev/null 2>&1 &
	echo $! > "$RUN/slot-led.pid"
fi

pid="$(cat "$RUN/slot-lid.pid" 2>/dev/null)"
if [ -z "$pid" ] || [ ! -d "/proc/$pid" ]; then
	sh "$SYS/lid.sh" loop > /dev/null 2>&1 &
	echo $! > "$RUN/slot-lid.pid"
fi

echo "|/bin/sh $SYS/coresave.sh %p %s %e %t" > /proc/sys/kernel/core_pattern 2>/dev/null

[ -f "$RUN/slotlink.session" ] && sh "$SYS/slotlink.sh" link down > /dev/null 2>&1

[ -f "$LOGS/slot.log" ] && mv -f "$LOGS/slot.log" "$LOGS/slot.log.1"
log "exec $SYS/slot"

# r2: keep a shell-side record even if the new executable never reaches main.
DIAG="$LOGS/slot-startup-r2.log"
MARKER="$RUN/slot-zh-ready.$$"
export SLOT_BOOT_MARKER="$MARKER"
{
    echo "slot zh-1.9.0-r2 launcher"
    date
    echo "root=$SD"
    uname -a
    ls -l "$SYS/slot" "$SYS/slot.original" /lib/ld-linux-aarch64.so.1
    free
} > "$DIAG" 2>&1
echo "r2 launcher: starting modified Slot; details in Logs/slot-startup-r2.log" > "$LOGS/slot.log"
sync
/lib/ld-linux-aarch64.so.1 "$SYS/slot" >> "$LOGS/slot.log" 2>&1 &
child=$!
echo "modified pid=$child" >> "$DIAG"
count=0
while [ "$count" -lt 30 ]; do
    [ -f "$MARKER" ] && break
    kill -0 "$child" 2>/dev/null || break
    sleep 1
    count=$((count + 1))
done
if [ -f "$MARKER" ]; then
    echo "modified first frame confirmed after ${count}s" >> "$DIAG"
    wait "$child"
    status=$?
    rm -f "$MARKER"
    echo "modified exit=$status (after successful boot)" >> "$DIAG"
    exit "$status"
fi
echo "modified failed to show first frame; falling back to original" >> "$DIAG"
if kill -0 "$child" 2>/dev/null; then
    kill "$child" 2>/dev/null
    sleep 1
    kill -0 "$child" 2>/dev/null && kill -9 "$child" 2>/dev/null
fi
wait "$child"
status=$?
echo "modified exit=$status (before first frame)" >> "$DIAG"
rm -f "$MARKER"
unset SLOT_BOOT_MARKER
if [ -f "$SYS/slot.original" ]; then
    echo "starting original Slot; see Logs/slot-original.log" >> "$DIAG"
    sync
    exec /lib/ld-linux-aarch64.so.1 "$SYS/slot.original" > "$LOGS/slot-original.log" 2>&1
fi
echo "original fallback binary missing" >> "$DIAG"
exit 1
