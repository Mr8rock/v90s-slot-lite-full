#!/bin/bash
# KNULLI V90S launcher for Slot Lite R31.
# Install at /userdata/roms/ports/slot.sh on the KNULLI userdata partition.
#
# - Called by global.bootgame at boot: honours /userdata/system/boot-target.conf
# - Called with "manual" from ES Ports: always launches slot
# - Stops KNULLI triggerhappy while slot runs so the power button uses slot's
#   fast doze/wake instead of KNULLI's system-wide suspend
# - Exit to ES via main menu "退出到萤火虫 ES" (right below "关于")
# - Shows a loading splash on /dev/fb0 while slot starts
set -u

SLOT_ROOT=/userdata/slot
LOG="$SLOT_ROOT/Logs/slot-v90s.log"
CFG=/userdata/system/boot-target.conf
MANUAL=0
[ "${1:-}" = "manual" ] && MANUAL=1

mkdir -p "$SLOT_ROOT/Logs"

# Boot target check (only for bootgame / automatic launch)
if [ "$MANUAL" -eq 0 ] && [ -f "$CFG" ]; then
    target="$(sed -n 's/^boot_target=//p' "$CFG" | head -1 | tr -d '\r')"
    if [ "$target" = "knulli" ]; then
        echo "boot_target=knulli -> ES $(date)" >> "$LOG"
        exit 0
    fi
fi

# Stop KNULLI hotkey daemon so slot owns the power button and gamepad
TH_DAEMON=/etc/init.d/S50triggerhappy
if [ -x "$TH_DAEMON" ]; then
    "$TH_DAEMON" stop >/dev/null 2>&1
fi
cleanup() {
    if [ -x "$TH_DAEMON" ]; then
        "$TH_DAEMON" start >/dev/null 2>&1
    fi
}
trap cleanup EXIT INT TERM

export SLOT_ROOT
export SLOT_KEYMAP=v90s
export BASEOS_PLATFORM=a133     # fbdev backend
export BASEOS_TARGET=v90s
export BASEOS_MODEL=V90S
export IS_DSOS=0
export SLOT_TRACE_INPUT=1       # diagnostics: Logs/input-trace.log
export ALSA_CONFIG_PATH=/usr/share/alsa/alsa.conf

cd "$SLOT_ROOT"

echo "===== slot-lite-v90s $(date) manual=$MANUAL =====" >> "$LOG"
echo "keymap=$SLOT_KEYMAP panel=4x3" >> "$LOG"

# Loading animation while slot boots (about 2s to first frame)
SPLASH_PID=""
if [ -x "$SLOT_ROOT/System/boot-splash" ]; then
    "$SLOT_ROOT/System/boot-splash" >/dev/null 2>&1 &
    SPLASH_PID=$!
    sleep 0.2
fi

/lib/ld-linux-aarch64.so.1 "$SLOT_ROOT/System/slot" >> "$LOG" 2>&1 &
SLOTPID=$!
sleep 2.5
if [ -n "$SPLASH_PID" ]; then
    kill "$SPLASH_PID" 2>/dev/null
    wait "$SPLASH_PID" 2>/dev/null
fi
wait "$SLOTPID"
RC=$?
echo "slot exited rc=$RC $(date)" >> "$LOG"
exit 0
