"""Matched date-pair differences at the predeclared 3 m sample centers."""
from dataclasses import dataclass
from datetime import date
import math

import numpy as np

from atlas_naip_tiles import ratio
from atlas_naip_zones import BAND, CORE, DEEP, FAR, SHARED

VARIANTS = ("primary", "deep", "far", "shared", "season", "prior")
MIN_SIDE = 100
MIN_WEIGHT = 500


@dataclass(frozen=True)
class Sample:
    values: np.ndarray
    codes: np.ndarray
    days: list[str]

    @classmethod
    def from_photo(cls, photo):
        values = ratio(photo.bands[:, 1::3, 1::3], photo.valid[1::3, 1::3])
        return cls(values, photo.dates[1::3, 1::3].copy(), photo.days)


def season(day):
    return date(2000, day.month, day.day).timetuple().tm_yday


def compare_days(first, last, completed, prior):
    """Apply even to exterior points in a seamline outside the activity."""
    a, b = date.fromisoformat(first), date.fromisoformat(last)
    valid = (a < b < completed and (b-a).days <= 1461 if prior else
             a < completed < b and max((completed-a).days, (b-completed).days) <= 1096)
    gap = abs(season(b)-season(a))
    return bool(valid), (b-a).days, min(gap, 366-gap)


def samples(zones, variant):
    interior = DEEP if variant == "deep" else CORE
    outside = FAR if variant == "far" else BAND
    inclusion = interior if variant == "shared" else (interior | SHARED)
    return (zones & inclusion) == interior, (zones & outside) != 0


def matched_sums(codes, mask, a, b):
    """For each date pair return n and the two sums on exactly the same points."""
    i = codes[mask]
    return np.bincount(i), np.bincount(i, a[mask]), np.bincount(i, b[mask])


def stratum(index, day_a, day_b, inside, near, variant, completed):
    valid, elapsed, delta = compare_days(day_a, day_b, completed, variant == "prior")
    def means(zone):
        if index >= len(zone[0]) or zone[0][index] == 0:
            return 0, None, None
        n = int(zone[0][index])
        return n, float(zone[1][index]/n), float(zone[2][index]/n)

    n, a, b = means(inside)
    m, x, y = means(near)
    why = "ok"
    if not valid:
        why = "dates"
    elif variant == "season" and delta > 60:
        why = "season"
    elif n < MIN_SIDE:
        why = "interior"
    elif m < MIN_SIDE:
        why = "exterior"
    return dict(first=day_a, last=day_b, elapsed_days=elapsed, season_days=delta,
                interior=n, exterior=m, first_in=a, last_in=b, first_out=x, last_out=y,
                reason=why, weight=min(n, m) if why == "ok" else 0)


def report(variant, pair, zones, obs, completed):
    inside, outer = samples(zones, variant)
    summary = dict(variant=variant, reason=pair["reason"], before=pair["before"], after=pair["after"],
                   interior=int(inside.sum()), exterior=int(outer.sum()),
                   measured_in=None, measured_out=None, dated_in=None, dated_out=None,
                   strata=None, matched=None, weight=None, first_in=None, last_in=None,
                   first_out=None, last_out=None, change_in=None, change_out=None, contrast=None)
    if pair["reason"] != "ok":
        return summary, []
    a, b = (obs[pair[k]] for k in ("before", "after"))
    if any(x.values.shape != zones.shape or x.codes.shape != zones.shape for x in (a, b)):
        raise ValueError("Samples are on different grids")
    observed = np.isfinite(a.values) & np.isfinite(b.values)
    dated = observed & (a.codes > 0) & (a.codes <= len(a.days)) & (b.codes > 0) & (b.codes <= len(b.days))
    codes = a.codes.astype("u2") * 256 + b.codes
    inner = matched_sums(codes, inside & dated, a.values, b.values)
    nearby = matched_sums(codes, outer & dated, a.values, b.values)
    groups = np.union1d(np.flatnonzero(inner[0]), np.flatnonzero(nearby[0]))
    cells = [stratum(i, a.days[i//256-1], b.days[i%256-1], inner, nearby, variant, completed) for i in groups]
    kept = [c for c in cells if c["weight"]]
    weight = sum(c["weight"] for c in kept)
    summary.update(measured_in=int(np.count_nonzero(inside & observed)),
                   measured_out=int(np.count_nonzero(outer & observed)),
                   dated_in=int(inner[0].sum()), dated_out=int(nearby[0].sum()),
                   strata=len(cells), matched=len(kept), weight=weight)
    if weight < MIN_WEIGHT:
        if not summary["interior"] or not summary["exterior"]:
            summary["reason"] = "empty_zone"
        elif not summary["dated_in"] or not summary["dated_out"]:
            summary["reason"] = "no_dated_sample"
        else:
            summary["reason"] = "insufficient_weight"
        return summary, cells
    for name in ("first_in", "last_in", "first_out", "last_out"):
        summary[name] = math.fsum(c["weight"]*c[name] for c in kept) / weight
    summary["change_in"] = summary["last_in"]-summary["first_in"]
    summary["change_out"] = summary["last_out"]-summary["first_out"]
    summary["contrast"] = summary["change_in"]-summary["change_out"]
    return summary, cells


def compare(zones, pairs, obs, completed):
    outcome, details = [], []
    for variant in VARIANTS:
        pair = pairs["prior" if variant == "prior" else "event"]
        summary, strata = report(variant, pair, zones, obs, date.fromisoformat(completed))
        outcome.append(summary)
        details.extend(dict(variant=variant, **s) for s in strata)
    return outcome, details
