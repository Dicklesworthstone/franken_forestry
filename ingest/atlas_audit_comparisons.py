"""Independent date pairing and arithmetic checks of the aerial study.

No spatial libraries, numeric packages or imports from the producer. Stored
counts stay separate from unobserved campaigns and from ineligible strata.
"""
from collections import Counter, defaultdict
from datetime import date
import math
from statistics import mean, median, quantiles

from atlas_verify_history import require


VIEWS = ("primary", "deep", "far", "shared", "season", "prior")
MEANS = ("first_in", "last_in", "first_out", "last_out")
RESULTS = (*MEANS, "change_in", "change_out", "contrast")
SUPPORT = ("measured_in", "measured_out", "dated_in", "dated_out", "strata", "matched", "weight")


def check(row, **values):
    """CSV or typed packet fields. Permit rounding error only for real quantities."""
    for k, v in values.items():
        found = row[k]
        if isinstance(v, float):
            valid = found is not None and found != "" and abs(float(found)-v) <= 1.e-10
        elif v is None:
            valid = found is None or found == ""
        else:
            valid = str(found) == str(v)
        require(valid, f'{row.get("activity_cn", "")} {k} expected {v}, found {found}')


def pairs(schedule, completed):
    prior, later = [], []
    for feed, days in schedule.items():
        require(days and min(days.values()) > 0, "Empty dates")
        if set(days).intersection(("undated", "conflict", "gap")):
            continue
        start, finish = date.fromisoformat(min(days)), date.fromisoformat(max(days))
        if finish < completed:
            prior.append((finish, feed, start))
        if start > completed:
            later.append((start, feed, finish))
    prior.sort(reverse=True)
    later.sort()
    if not prior:
        return {k: dict(before=None, after=None, reason="no_before") for k in ("prior", "event")}
    end, key, start = prior[0]
    if len(prior) < 2:
        earlier = dict(before=None, after=key, reason="no_prior")
    else:
        last, older, first = prior[1]
        why = "ok" if (end-first).days <= 1461 else "too_long"
        earlier = dict(before=older, after=key, reason=why if last < start else "overlap")
    if later:
        _, after, last = later[0]
        valid = (completed-start).days <= 1096 and (last-completed).days <= 1096
        event = dict(before=key, after=after, reason="ok" if valid else "too_long")
    else:
        event = dict(before=key, after=None, reason="no_after")
    return dict(event=event, prior=earlier)


def stratum(row, completion, variant):
    a, b = map(date.fromisoformat, (row["first"], row["last"]))
    n, m = int(row["interior"]), int(row["exterior"])
    require(n+m > 0 and min(n, m) >= 0, "Empty date pair")
    for count, k in zip((n, n, m, m), MEANS, strict=True):
        if count:
            require(abs(float(row[k])) <= 1.000000000001, "Invalid mean ratio")
        else:
            check(row, **{k: None})
    gap = abs((b.replace(year=2000)-a.replace(year=2000)).days)
    delta = min(gap, 366-gap)
    ok = (a < b < completion and (b-a).days <= 1461) if variant == "prior" else (
        a < completion < b and (completion-a).days <= 1096 and (b-completion).days <= 1096)
    reason = next((why for invalid, why in (
        (not ok, "dates"), (variant == "season" and delta > 60, "season"),
        (n < 100, "interior"), (m < 100, "exterior")) if invalid), "ok")
    w = min(n, m) if reason == "ok" else 0
    check(row, elapsed_days=(b-a).days, season_days=delta, reason=reason, weight=w)
    return w


def contrast(record, counts, pair, rows):
    v = record["variant"]
    n = counts["deep" if v == "deep" else "core"]
    if v == "shared":
        n = counts["inclusive"]
    m = counts["far" if v == "far" else "near"]
    check(record, before=pair["before"], after=pair["after"], interior=n, exterior=m)
    if pair["reason"] != "ok":
        require(not rows, "Matching attempted without a pair")
        check(record, reason=pair["reason"], **dict.fromkeys(SUPPORT+RESULTS))
        return
    dates = [(row["first"], row["last"]) for row in rows]
    require(dates == sorted(set(dates)), "Repeated or unordered date pair")
    a, b = int(record["measured_in"]), int(record["measured_out"])
    i = sum(int(r["interior"]) for r in rows)
    j = sum(int(r["exterior"]) for r in rows)
    require(0 <= i <= a <= n and 0 <= j <= b <= m, "Counts exceed support")
    completed = date.fromisoformat(record["completed"])
    chosen = [(w, r) for r in rows if (w := stratum(r, completed, v))]
    weight = sum(w for w, _ in chosen)
    check(record, matched=len(chosen), strata=len(rows), weight=weight, dated_in=i, dated_out=j)
    if weight < 500:
        why = "no_dated_sample" if min(i, j) == 0 else "insufficient_weight"
        check(record, reason="empty_zone" if min(n, m) == 0 else why, **dict.fromkeys(RESULTS))
        return
    changes = {k: sum(float(r[k])*w for w, r in chosen)/weight for k in MEANS}
    inside = changes["last_in"]-changes["first_in"]
    exterior = changes["last_out"]-changes["first_out"]
    check(record, reason="ok", **changes, change_in=inside, change_out=exterior, contrast=inside-exterior)


def spatial_counts(zones):
    hist = Counter(zones)
    require(set(hist) <= {0, 1, 3, 5, 7, 13, 15, 16, 48}, "Invalid region")
    return dict(inside=sum(hist[i] for i in (1, 3, 5, 7, 13, 15)),
                shared=hist[3]+hist[7]+hist[15], core=hist[5]+hist[13], deep=hist[13],
                inclusive=hist[5]+hist[7]+hist[13]+hist[15], near=hist[16]+hist[48], far=hist[48])


def recount(zones, samples, pair, cases, rows):
    """Rebuild support and means with scalar arithmetic on common locations.

    Partition by distinct region bits before recombining them for each
    comparison. This does not reuse the producer's selection masks.
    """
    if pair["reason"] != "ok":
        return
    (a, x), (b, y) = [samples[pair[k]] for k in ("before", "after")]
    places = defaultdict(lambda: [0, 0., 0.])
    observed = Counter()
    for code, start, end, d1, d2 in zip(zones, a, b, x, y, strict=True):
        if code in (0, 1, 3) or not math.isfinite(start) or not math.isfinite(end):
            continue
        observed[code] += 1
        if not d1 or not d2:
            continue
        group = places[code, d1, d2]
        group[0] += 1
        group[1] += start
        group[2] += end
    for v, record in cases.items():
        inner = {"deep": {13}, "shared": {5, 7, 13, 15}}.get(v, {5, 13})
        outer = {48} if v == "far" else {16, 48}
        check(record, measured_in=sum(observed[c] for c in inner), measured_out=sum(observed[c] for c in outer))
        days = defaultdict(lambda: [[0, 0., 0.], [0, 0., 0.]])
        for (code, first, last), totals in places.items():
            if code in inner or code in outer:
                combined = days[first, last][int(code in outer)]
                for i, total in enumerate(totals):
                    combined[i] += total
        expected = sorted(days.items())
        for ((first, last), (inside, outside)), r in zip(expected, rows[v], strict=True):
            n, a0, a1 = inside
            m, b0, b1 = outside
            check(r, first=date.fromordinal(first).isoformat(), last=date.fromordinal(last).isoformat(),
                  interior=n, exterior=m, first_in=a0/n if n else None, last_in=a1/n if n else None,
                  first_out=b0/m if m else None, last_out=b1/m if m else None)


def describe(data):
    values = [x for _, x in data if x is not None]
    areas = {area for area, x in data if x is not None}
    omitted = [mean(x for area, x in data if area != d and x is not None)
               for d in areas] if len(areas) > 1 else []
    q = quantiles(values, method="inclusive") if len(values) > 1 else values
    return dict(activities=len(data), supported=len(values), districts=len(areas), negative=sum(x < 0 for x in values),
                mean=mean(values) if values else None, median=median(values) if values else None,
                q25=q[0] if q else None, q75=q[-1] if q else None,
                min_drop_district=min(omitted, default=None), max_drop_district=max(omitted, default=None))


def summaries(records, rows):
    outputs = defaultdict(list)
    for item in records.values():
        p = item["primary"]
        district = p["district"]
        label = p["activity"]
        group = "Stand Clearcut" if label.startswith("Stand Clearcut") else label
        for name in ("All records", group):
            for variant, r in item.items():
                raw = r["contrast"]
                outputs[name, variant].append((district, float(raw) if raw else None))
                if variant != "primary":
                    common = outputs[name, "primary_alongside_"+variant]
                    differences = outputs[name, "primary_minus_"+variant]
                    if raw and p["contrast"]:
                        common.append((district, float(p["contrast"])))
                        differences.append((district, float(p["contrast"])-float(raw)))
    for row in rows:
        key = row["activity_group"], row["contrast"]
        require(key in outputs, "Unknown summary row")
        check(row, **describe(outputs.pop(key)))
    require(not outputs, "Missing summary rows")
