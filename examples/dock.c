// A lift made of numbers, so that dock.bear runs without a robot. On a real one
// these three functions talk to the gate switch, the height sensor and the
// motor driver.
#include <stdbool.h>
#include <stdio.h>
#include <time.h>

static double at = 0, speed = 0, last = -1, shown = -1; // metres, m/s, seconds

static double now(void) {
    struct timespec t;
    timespec_get(&t, TIME_UTC);
    return (double)t.tv_sec + (double)t.tv_nsec / 1e9;
}

static void move(void) {
    double t = now();
    if (last >= 0) at += speed * (t - last);
    last = t;
    if (at - shown >= 0.25 || at < shown) { // a line for every 25 cm
        shown = at;
        printf("  %.2f m  ", at);
        for (int i = 0; i < (int)(at * 12); i++) putchar('=');
        puts("[]");
        fflush(stdout);
    }
}

void lift(double v) { // in m/s
    move();
    speed = v;
}

bool height(double *out) {
    move();
    *out = at;
    return true;
}

// somebody opens the gate while the lift is on its way to the top
bool gate_closed(void) {
    static bool open;
    if (!open && at > 2.4) {
        open = true;
        puts("  the gate opens!");
        fflush(stdout);
    }
    return !open;
}
