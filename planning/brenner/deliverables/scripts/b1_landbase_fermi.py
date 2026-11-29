#!/usr/bin/env python3
"""B1 landbase Fermi (read-only, deterministic). Run: python3 -I b1_landbase_fermi.py

Inputs are stated below; ASSUMED values are labelled. Outputs:
 1. Cell counts for FS-1 (100,000 ac) at 30 m and 10 m.
 2. Area error of centre-in rasterization (binary membership) vs exact coverage fractions, for
    (a) a 40-acre stand (square, random offset and rotation) and (b) a riparian SMZ strip
    50 ft each side of a straight stream reach 1 km long, at 30 m, 10 m and 5 m cells.
 3. Lidar point volume for FS-1 at the 3DEP QL2 floor.
"""
import math
import random

ACRE_M2 = 4046.8564224          # exact (international acre)
FS1_ACRES = 100_000             # question_of_record FS-1
STAND_ACRES = 40                # ASSUMED mean stand size
SMZ_HALF_WIDTH_M = 50 * 0.3048  # ASSUMED 50 ft each side (a common BMP width; state rules vary)
REACH_M = 1000.0
QL2_PTS_PER_M2 = 2.0            # E260: 3DEP baseline QL2 >= 2 points/m^2
LAS_PDRF6_BYTES = 30            # [U] LAS 1.4 point data record format 6 length
MINING_LAS_CAP = 2_000_000      # franken_mining/crates/fmine-io/src/las.rs:29
TRIALS = 400
rng = random.Random(20261127)


def inside_rotated_rect(x, y, cx, cy, hw, hh, th):
    c, s = math.cos(th), math.sin(th)
    dx, dy = x - cx, y - cy
    u = dx * c + dy * s
    v = -dx * s + dy * c
    return abs(u) <= hw and abs(v) <= hh


def raster_area(cell, cx, cy, hw, hh, th):
    r = math.hypot(hw, hh) + cell
    i0, i1 = math.floor((cx - r) / cell), math.ceil((cx + r) / cell)
    j0, j1 = math.floor((cy - r) / cell), math.ceil((cy + r) / cell)
    n = 0
    for i in range(i0, i1 + 1):
        x = (i + 0.5) * cell
        for j in range(j0, j1 + 1):
            if inside_rotated_rect(x, (j + 0.5) * cell, cx, cy, hw, hh, th):
                n += 1
    return n * cell * cell


def trial_errors(cell, hw, hh):
    true_area = 4 * hw * hh
    errs = []
    for _ in range(TRIALS):
        cx, cy = rng.uniform(0, cell), rng.uniform(0, cell)
        th = rng.uniform(0, math.pi / 2)
        errs.append((raster_area(cell, cx, cy, hw, hh, th) - true_area) / true_area)
    errs.sort()
    mean_abs = sum(abs(e) for e in errs) / len(errs)
    p95 = sorted(abs(e) for e in errs)[int(0.95 * len(errs)) - 1]
    return mean_abs, p95


def main():
    area = FS1_ACRES * ACRE_M2
    print(f"FS-1 area = {area/1e6:.1f} km^2")
    for cell in (30, 10):
        print(f"  cells at {cell} m = {area/cell**2:,.0f}")
    stands = FS1_ACRES / STAND_ACRES
    side = math.sqrt(STAND_ACRES * ACRE_M2)
    print(f"stands (ASSUMED {STAND_ACRES} ac mean) = {stands:,.0f}; square side = {side:.1f} m")
    print("\nCentre-in rasterization error (exact coverage fractions have zero geometric error):")
    for cell in (30, 10, 5):
        m, p = trial_errors(cell, side / 2, side / 2)
        print(f"  40-ac stand, {cell:2d} m cells: mean |err| = {100*m:5.2f}%  p95 = {100*p:5.2f}%")
    for cell in (30, 10, 5):
        m, p = trial_errors(cell, REACH_M / 2, SMZ_HALF_WIDTH_M)
        print(f"  SMZ strip 2x{SMZ_HALF_WIDTH_M:.2f} m x 1 km, {cell:2d} m cells: mean |err| = {100*m:6.2f}%  p95 = {100*p:6.2f}%")
    pts = area * QL2_PTS_PER_M2
    print(f"\nLidar at QL2 floor: {pts:,.0f} points = {pts*LAS_PDRF6_BYTES/1e9:.1f} GB uncompressed;"
          f" {pts/MINING_LAS_CAP:,.0f}x mining's per-import cap")


if __name__ == "__main__":
    main()
