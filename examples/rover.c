// The body of the robot, made of numbers, so that it drives without one. On a
// real robot these two functions talk to the distance sensor and the wheels.
#include <stdbool.h>
#include <stdio.h>
#include <time.h>

static double left = 2, speed = 0, last = -1, shown = 9; // metres, m/s, seconds

static double now(void) {
    struct timespec t;
    timespec_get(&t, TIME_UTC);
    return (double)t.tv_sec + (double)t.tv_nsec / 1e9;
}

static void roll(void) {
    double t = now();
    if (last >= 0) left -= speed * (t - last);
    last = t;
    if (shown - left >= 0.2) { // a line for every 20 cm
        shown = left;
        printf("  %.2f m  [o]", left);
        for (int i = 0; i < (int)(left * 16); i++) putchar(' ');
        puts("|");
        fflush(stdout);
    }
}

void drive(double v) { // in m/s
    roll();
    speed = v;
}

bool room(double *out) { // `false` would be no new reading
    roll();
    *out = left;
    return true;
}
