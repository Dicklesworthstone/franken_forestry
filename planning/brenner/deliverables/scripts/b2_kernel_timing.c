/* B2 probe: wall-clock cost of (a) one individual-tree growth cycle in the
 * functional form of FVS-SN's large-tree diameter model (sn/dgf.f:290-328:
 * ln(DDS) = b0 + b1 ln D + b2 D^2 + b3 ln CR + b4 RELHT + b5 BA + b6 PBAL + type
 * dummies), plus a logistic mortality and a height increment, and (b) one
 * stem merchandised by dynamic-programming bucking over a 1-ft grid against
 * three product specs, using a cumulative-volume table from a taper curve.
 *
 * ALL COEFFICIENTS ARE SYNTHETIC. This measures cost, not forest behaviour.
 * Build and run (single file; not a cargo build):
 *   clang -O2 -o <scratch>/b2_kernel_timing b2_kernel_timing.c -lm
 *   <scratch>/b2_kernel_timing [n_trees] [n_stems]
 */
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <time.h>

static double now_s(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return ts.tv_sec + ts.tv_nsec * 1e-9;
}

static uint64_t rng = 0x9E3779B97F4A7C15ull;
static double urand(void) { /* xorshift64* */
    rng ^= rng >> 12; rng ^= rng << 25; rng ^= rng >> 27;
    return (double)((rng * 2685821657736338717ull) >> 11) * (1.0 / 9007199254740992.0);
}

typedef struct { float dbh, ht, cr, tpa, relht, pbal; int sp; } Tree;

/* (a) one growth cycle for n trees; returns a checksum so work is not elided */
static double grow_cycle(Tree *t, int n, const double *c, double ba) {
    double sum = 0.0;
    for (int i = 0; i < n; i++) {
        double d = t[i].dbh;
        double dds = c[0] + c[1] * log(d) + c[2] * d * d + c[3] * log(t[i].cr * 100.0)
                   + c[4] * t[i].relht + c[5] * ba + c[6] * t[i].pbal + c[7];
        double dg = sqrt(d * d + exp(dds)) - d;                 /* DDS -> DG */
        double pm = 1.0 / (1.0 + exp(c[8] + c[9] * d));          /* mortality */
        double htg = c[10] * pow(t[i].ht, 0.5) * (1.0 - t[i].relht * 0.3);
        t[i].dbh = (float)(d + dg);
        t[i].ht = (float)(t[i].ht + htg);
        t[i].tpa = (float)(t[i].tpa * (1.0 - pm));
        sum += t[i].dbh * t[i].tpa;
    }
    return sum;
}

/* (b) DP bucking of one stem. Taper: dib(h) = D*0.9*((H-h)/(H-4.5))^0.75
 * (synthetic). Grid of 1 ft from a 1-ft stump. Products: sawlog (small-end
 * dib >= 8 in, 12..40 ft step 2, value 1.30/cuft), chip-n-saw (>= 6 in,
 * 8..20 ft step 2, 0.85/cuft), pulp (>= 2 in, 5..40 ft step 1, 0.35/cuft). */
#define MAXL 160
static double buck_stem(double D, double H) {
    double cum[MAXL + 2], dib[MAXL + 2], best[MAXL + 2];
    int L = (int)H; if (L > MAXL) L = MAXL;
    cum[0] = 0.0;
    for (int k = 0; k <= L; k++) {
        double h = 1.0 + k;
        double x = (H - h) / (H - 4.5); if (x < 0) x = 0;
        dib[k] = D * 0.9 * pow(x, 0.75);
        if (k > 0) { /* Smalian on the 1-ft segment, cuft */
            double a0 = 0.005454 * dib[k - 1] * dib[k - 1], a1 = 0.005454 * dib[k] * dib[k];
            cum[k] = cum[k - 1] + 0.5 * (a0 + a1);
        }
    }
    static const struct { double min_dib; int lo, hi, step; double val; } P[3] = {
        {8.0, 12, 40, 2, 1.30}, {6.0, 8, 20, 2, 0.85}, {2.0, 5, 40, 1, 0.35}};
    for (int p = L; p >= 0; p--) {
        double b = 0.0; /* leave the rest in the woods */
        for (int q = 0; q < 3; q++)
            for (int len = P[q].lo; len <= P[q].hi; len += P[q].step) {
                int e = p + len + (q < 2 ? 1 : 0); /* trim allowance */
                if (e > L) break;
                if (dib[e] < P[q].min_dib) break;
                double v = P[q].val * (cum[e] - cum[p]) + best[e];
                if (v > b) b = v;
            }
        best[p] = b;
    }
    return best[0];
}

int main(int argc, char **argv) {
    int n = argc > 1 ? atoi(argv[1]) : 2000000;
    int m = argc > 2 ? atoi(argv[2]) : 200000;
    Tree *t = malloc(sizeof(Tree) * (size_t)n);
    for (int i = 0; i < n; i++) {
        t[i].dbh = (float)(2.0 + 14.0 * urand()); t[i].ht = (float)(20.0 + 80.0 * urand());
        t[i].cr = (float)(0.2 + 0.5 * urand()); t[i].tpa = (float)(1.0 + 20.0 * urand());
        t[i].relht = (float)urand(); t[i].pbal = (float)(150.0 * urand()); t[i].sp = i % 8;
    }
    const double c[11] = {-1.5, 0.85, -0.0004, 0.45, 0.25, -0.002, -0.0015, 0.05, 4.5, -0.25, 0.08};
    double chk = 0.0, t0 = now_s();
    int cycles = 5;
    for (int k = 0; k < cycles; k++) chk += grow_cycle(t, n, c, 110.0);
    double tg = now_s() - t0;
    t0 = now_s();
    for (int j = 0; j < m; j++) chk += buck_stem(6.0 + 14.0 * urand(), 50.0 + 60.0 * urand());
    double tb = now_s() - t0;
    printf("growth: %d trees x %d cycles in %.3f s = %.1f ns per tree-cycle\n",
           n, cycles, tg, 1e9 * tg / ((double)n * cycles));
    printf("bucking: %d stems in %.3f s = %.2f us per stem\n", m, tb, 1e6 * tb / m);
    printf("checksum %.6e\n", chk);
    free(t);
    return 0;
}
