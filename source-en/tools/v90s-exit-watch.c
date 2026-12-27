/*
 * exit-watch for slot-lite-v90s (KNULLI / Powkiddy V90S)
 *
 * Watches Start (0x13b) + L1 (0x136) held for 2 seconds and sends SIGTERM
 * to the slot process so ES can take over.
 *
 * Reads 24-byte evdev frames from /dev/input/event4 on a persistent fd
 * (no timeout kill, so no events are lost in gaps). Verified against real
 * V90S input-trace.log where both codes are reported with value 1/0.
 *
 * Build:
 *   zig cc -target aarch64-linux-gnu -static -O2 v90s-exit-watch.c -o exit-watch
 * Usage:
 *   exit-watch <slot_pid> [/dev/input/event4]
 */
#include <fcntl.h>
#include <linux/input.h>
#include <signal.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <unistd.h>

#define BTN_L1_CODE    0x136
#define BTN_START_CODE 0x13b
#define HOLD_MS        2000
#define EVENT_BYTES    24
#define LOG_PATH       "/userdata/slot/Logs/exit-watch.log"

static void log_line(const char *msg) {
    FILE *f = fopen(LOG_PATH, "a");
    if (!f) return;
    fprintf(f, "%ld %s\n", (long)time(NULL), msg);
    fclose(f);
}

int main(int argc, char **argv) {
    if (argc < 2) return 1;
    pid_t slot_pid = (pid_t)atoi(argv[1]);
    const char *dev = argc > 2 ? argv[2] : "/dev/input/event4";

    int fd = open(dev, O_RDONLY);
    if (fd < 0) {
        log_line("exit-watch: open failed");
        perror("exit-watch: open");
        return 2;
    }

    char msg[128];
    snprintf(msg, sizeof(msg), "started pid=%d dev=%s", (int)slot_pid, dev);
    log_line(msg);

    int l1 = 0, start = 0, holding = 0;
    long long since = 0;

    for (;;) {
        if (kill(slot_pid, 0) != 0) {
            log_line("slot pid gone, stopping");
            break;
        }
        unsigned char buf[EVENT_BYTES];
        ssize_t n = read(fd, buf, sizeof(buf));
        if (n != EVENT_BYTES) continue;

        uint16_t type = (uint16_t)(buf[16] | (buf[17] << 8));
        uint16_t code = (uint16_t)(buf[18] | (buf[19] << 8));
        int32_t  val  = (int32_t)((uint32_t)buf[20] | ((uint32_t)buf[21] << 8) |
                                  ((uint32_t)buf[22] << 16) | ((uint32_t)buf[23] << 24));

        if (type != EV_KEY) continue;
        if (code == BTN_L1_CODE)    l1    = (val == 1);
        if (code == BTN_START_CODE) start = (val == 1);

        struct timespec ts;
        clock_gettime(CLOCK_MONOTONIC, &ts);
        long long now_ms = (long long)ts.tv_sec * 1000 + ts.tv_nsec / 1000000;

        if (l1 && start) {
            if (!holding) {
                holding = 1;
                since = now_ms;
            } else if (now_ms - since >= HOLD_MS) {
                log_line("combo held 2s -> SIGTERM to slot");
                kill(slot_pid, SIGTERM);
                break;
            }
        } else {
            holding = 0;
        }
    }

    close(fd);
    return 0;
}
