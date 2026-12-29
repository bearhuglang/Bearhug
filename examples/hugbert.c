// Hugbert's body and a person, both made of numbers, so that he can give a hug
// without either. On the real one these five functions talk to his wheels, his
// arms and his sensors.
//
//   bearhug run hugbert.bear hugbert.c             a whole hug
//   HUG=short bearhug run hugbert.bear hugbert.c   you let go in the middle of it
//   HUG=no bearhug run hugbert.bear hugbert.c      you'd rather not
#include <math.h>
#include <stdbool.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

static double left = 1.6, speed = 0, pull = 0, press = 0; // m, m/s, N, N
static double last = -1, there = -1, held = -1;           // when it was, in seconds
static double shown = 9, told = 0;

static double now(void) {
    struct timespec t;
    timespec_get(&t, TIME_UTC);
    return (double)t.tv_sec + (double)t.tv_nsec / 1e9;
}

static bool you(const char *do_what) {
    const char *h = getenv("HUG");
    return h && strcmp(h, do_what) == 0;
}

static void live(void) {
    double t = now(), dt = last < 0 ? 0 : t - last;
    last = t;
    left -= speed * dt;
    press += (pull - press) * fmin(1, dt * 8); // arms and people are soft
    if (there < 0 && left < 0.42) there = t;
    if (speed > 0 && shown - left >= 0.2) { // a line for every 20 cm
        shown = left;
        printf("  %.1f m  (o.o)", left);
        for (int i = 0; i < (int)(left * 14); i++) putchar(' ');
        puts("\\o/");
        fflush(stdout);
    }
    if (press - told >= 1.5) { // and one for every 1.5 N
        told = press;
        printf("  %.1f N  (-.-)\\o/\n", press);
        fflush(stdout);
    }
}

void drive(double v) { // in m/s
    live();
    speed = v;
}

void squeeze(double f) { // in N
    live();
    pull = f;
}

bool room(double *out) { // `false` would be no new reading
    live();
    *out = left;
    return true;
}

bool felt(double *out) {
    live();
    *out = press;
    return true;
}

// you press it a second after he got to you
bool heart(bool *out) {
    live();
    bool yes = there >= 0 && last - there > 1 && !you("no");
    if (yes && held < 0) {
        held = last;
        puts("  you press his heart");
        fflush(stdout);
    }
    *out = yes && !(you("short") && last - held > 1.2);
    return true;
}
